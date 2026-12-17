use std::collections::BTreeMap;

use crate::Error;
use crate::parser::{Filter, Node};
use crate::value::Value;

/// Variables available to a template.
pub type Context = BTreeMap<String, Value>;

/// Renders nodes. `{{ }}` output is HTML-escaped unless the `raw` filter is
/// used.
///
/// # Errors
/// `Undefined` or `Type`.
pub fn render(nodes: &[Node], ctx: &Context) -> Result<String, Error> {
    let mut out = String::new();
    let mut scopes: Vec<Context> = vec![ctx.clone()];
    render_into(nodes, &mut scopes, &mut out)?;
    Ok(out)
}

fn lookup<'a>(scopes: &'a [Context], path: &[String]) -> Option<&'a Value> {
    let keys: Vec<&str> = path.iter().map(String::as_str).collect();
    let (first, rest) = keys.split_first()?;
    scopes
        .iter()
        .rev()
        .find_map(|s| s.get(*first))
        .and_then(|v| v.get_path(rest))
}

fn render_into(nodes: &[Node], scopes: &mut Vec<Context>, out: &mut String) -> Result<(), Error> {
    for node in nodes {
        match node {
            Node::Text(t) => out.push_str(t),
            Node::Expr { path, filters } => {
                let value = lookup(scopes, path).cloned();
                let (text, raw) = apply_filters(value, path, filters)?;
                if raw {
                    out.push_str(&text);
                } else {
                    out.push_str(&escape(&text));
                }
            }
            Node::If {
                negate,
                path,
                then,
                otherwise,
            } => {
                let truthy = lookup(scopes, path).is_some_and(Value::truthy);
                let branch = if truthy == *negate { otherwise } else { then };
                render_into(branch, scopes, out)?;
            }
            Node::For { var, path, body } => {
                let items = match lookup(scopes, path) {
                    Some(Value::List(items)) => items.clone(),
                    Some(_) => {
                        return Err(Error::Type(format!("cannot loop over {}", path.join("."))));
                    }
                    None => return Err(Error::Undefined(path.join("."))),
                };
                let len = items.len();
                for (i, item) in items.into_iter().enumerate() {
                    let mut info = BTreeMap::new();
                    info.insert(
                        "index".to_string(),
                        Value::Int(i64::try_from(i + 1).unwrap_or(i64::MAX)),
                    );
                    info.insert("first".to_string(), Value::Bool(i == 0));
                    info.insert("last".to_string(), Value::Bool(i + 1 == len));
                    let mut scope = Context::new();
                    scope.insert(var.clone(), item);
                    scope.insert("loop".to_string(), Value::Map(info));
                    scopes.push(scope);
                    let result = render_into(body, scopes, out);
                    scopes.pop();
                    result?;
                }
            }
        }
    }
    Ok(())
}

fn apply_filters(
    value: Option<Value>,
    path: &[String],
    filters: &[Filter],
) -> Result<(String, bool), Error> {
    let mut raw = false;
    let mut current = value;
    for f in filters {
        match f {
            Filter::Default(d) => {
                if current.as_ref().is_none_or(|v| !v.truthy()) {
                    current = Some(Value::Str(d.clone()));
                }
                continue;
            }
            Filter::Raw => {
                raw = true;
                continue;
            }
            _ => {}
        }
        let v = current
            .take()
            .ok_or_else(|| Error::Undefined(path.join(".")))?;
        current = Some(match (f, v) {
            (Filter::Upper, v) => Value::Str(v.to_string().to_uppercase()),
            (Filter::Lower, v) => Value::Str(v.to_string().to_lowercase()),
            (Filter::Trim, v) => Value::Str(v.to_string().trim().to_string()),
            (Filter::Len, Value::Str(s)) => {
                Value::Int(i64::try_from(s.chars().count()).unwrap_or(i64::MAX))
            }
            (Filter::Len, Value::List(l)) => Value::Int(i64::try_from(l.len()).unwrap_or(i64::MAX)),
            (Filter::Join(sep), Value::List(l)) => Value::Str(
                l.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(sep),
            ),
            (f, _) => return Err(Error::Type(format!("{f:?} on {}", path.join(".")))),
        });
    }
    let v = current.ok_or_else(|| Error::Undefined(path.join(".")))?;
    Ok((v.to_string(), raw))
}

/// Escapes `& < > " '` for HTML.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}
