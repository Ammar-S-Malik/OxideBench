use crate::Error;
use crate::lexer::Piece;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    Upper,
    Lower,
    Trim,
    Len,
    /// Output without HTML escaping.
    Raw,
    Default(String),
    Join(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    Text(String),
    Expr {
        path: Vec<String>,
        filters: Vec<Filter>,
    },
    If {
        negate: bool,
        path: Vec<String>,
        then: Vec<Node>,
        otherwise: Vec<Node>,
    },
    For {
        var: String,
        path: Vec<String>,
        body: Vec<Node>,
    },
}

enum Frame {
    If {
        negate: bool,
        path: Vec<String>,
        then: Vec<Node>,
        in_else: bool,
    },
    For {
        var: String,
        path: Vec<String>,
    },
}

/// Builds the node tree.
///
/// # Errors
/// `BadTag`, `UnknownFilter`, `Unexpected` or `MissingEnd`.
pub fn parse(pieces: &[Piece]) -> Result<Vec<Node>, Error> {
    let mut stack: Vec<(Frame, Vec<Node>)> = Vec::new();
    let mut current: Vec<Node> = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Text(t) => current.push(Node::Text(t.clone())),
            Piece::Expr(e) => current.push(parse_expr(e)?),
            Piece::Tag(tag) => {
                let words: Vec<&str> = tag.split_whitespace().collect();
                match words.as_slice() {
                    ["if", "not", p] => {
                        let frame = Frame::If {
                            negate: true,
                            path: path(p),
                            then: Vec::new(),
                            in_else: false,
                        };
                        stack.push((frame, std::mem::take(&mut current)));
                    }
                    ["if", p] => {
                        let frame = Frame::If {
                            negate: false,
                            path: path(p),
                            then: Vec::new(),
                            in_else: false,
                        };
                        stack.push((frame, std::mem::take(&mut current)));
                    }
                    ["for", var, "in", p] => {
                        let frame = Frame::For {
                            var: (*var).to_string(),
                            path: path(p),
                        };
                        stack.push((frame, std::mem::take(&mut current)));
                    }
                    ["else"] => match stack.last_mut() {
                        Some((
                            Frame::If {
                                then,
                                in_else: in_else @ false,
                                ..
                            },
                            _,
                        )) => {
                            *then = std::mem::take(&mut current);
                            *in_else = true;
                        }
                        _ => return Err(Error::Unexpected("else".into())),
                    },
                    ["end"] => {
                        let (frame, outer) =
                            stack.pop().ok_or_else(|| Error::Unexpected("end".into()))?;
                        let body = std::mem::replace(&mut current, outer);
                        current.push(match frame {
                            Frame::If {
                                negate,
                                path,
                                then,
                                in_else,
                            } => {
                                let (then, otherwise) = if in_else {
                                    (then, body)
                                } else {
                                    (body, Vec::new())
                                };
                                Node::If {
                                    negate,
                                    path,
                                    then,
                                    otherwise,
                                }
                            }
                            Frame::For { var, path } => Node::For { var, path, body },
                        });
                    }
                    _ => return Err(Error::BadTag(tag.clone())),
                }
            }
        }
    }
    if stack.is_empty() {
        Ok(current)
    } else {
        Err(Error::MissingEnd)
    }
}

fn path(p: &str) -> Vec<String> {
    p.split('.').map(str::to_string).collect()
}

fn parse_expr(src: &str) -> Result<Node, Error> {
    let mut parts = src.split('|').map(str::trim);
    let head = parts.next().unwrap_or_default();
    if head.is_empty() || head.contains(char::is_whitespace) {
        return Err(Error::BadTag(src.to_string()));
    }
    let filters = parts.map(parse_filter).collect::<Result<_, _>>()?;
    Ok(Node::Expr {
        path: path(head),
        filters,
    })
}

fn parse_filter(src: &str) -> Result<Filter, Error> {
    let (name, arg) = match src.split_once('(') {
        Some((name, rest)) => {
            let inner = rest
                .strip_suffix(')')
                .ok_or_else(|| Error::BadTag(src.to_string()))?
                .trim();
            let text = inner
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or_else(|| Error::BadTag(src.to_string()))?;
            (name.trim(), Some(text.to_string()))
        }
        None => (src, None),
    };
    match (name, arg) {
        ("upper", None) => Ok(Filter::Upper),
        ("lower", None) => Ok(Filter::Lower),
        ("trim", None) => Ok(Filter::Trim),
        ("len", None) => Ok(Filter::Len),
        ("raw", None) => Ok(Filter::Raw),
        ("default", Some(a)) => Ok(Filter::Default(a)),
        ("join", Some(a)) => Ok(Filter::Join(a)),
        _ => Err(Error::UnknownFilter(src.to_string())),
    }
}
