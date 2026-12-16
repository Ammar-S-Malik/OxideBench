// OXIDEBENCH-CANARY-b20922bd40ec4b5d8911f996bd313414
use zero_copy_tokenizer::Token::{Ident, Number, Punct, Str};
use zero_copy_tokenizer::{TokenizeError, tokenize};

#[test]
fn mixed_input() {
    let toks = tokenize("let x_1 = 3.14 + foo(\"hi\");").unwrap();
    assert_eq!(
        toks,
        vec![
            Ident("let"),
            Ident("x_1"),
            Punct('='),
            Number("3.14"),
            Punct('+'),
            Ident("foo"),
            Punct('('),
            Str("hi"),
            Punct(')'),
            Punct(';'),
        ]
    );
}

#[test]
fn tokens_borrow_from_the_input() {
    let input = String::from("alpha 42 \"beta\" _g7");
    let toks = tokenize(&input).unwrap();
    assert_eq!(toks.len(), 4);
    let range = input.as_bytes().as_ptr_range();
    for t in &toks {
        let s = match t {
            Ident(s) | Number(s) | Str(s) => *s,
            Punct(_) => continue,
        };
        assert!(
            range.contains(&s.as_ptr()),
            "{t:?} was not borrowed from the input"
        );
    }
}

#[test]
fn escaped_quotes_stay_raw() {
    assert_eq!(
        tokenize(r#""a\"b" c"#).unwrap(),
        vec![Str(r#"a\"b"#), Ident("c")]
    );
    assert_eq!(
        tokenize(r#""x\\" y"#).unwrap(),
        vec![Str(r"x\\"), Ident("y")]
    );
}

#[test]
fn dots_after_numbers() {
    assert_eq!(tokenize("1.").unwrap(), vec![Number("1"), Punct('.')]);
    assert_eq!(
        tokenize("1.5.2").unwrap(),
        vec![Number("1.5"), Punct('.'), Number("2")]
    );
    assert_eq!(tokenize("007").unwrap(), vec![Number("007")]);
}

#[test]
fn digits_then_letters() {
    assert_eq!(tokenize("12ab").unwrap(), vec![Number("12"), Ident("ab")]);
}

#[test]
fn unterminated_string_reports_offset() {
    assert_eq!(tokenize("ok \"never"), Err(TokenizeError { offset: 3 }));
    assert_eq!(tokenize("é \"x\\\""), Err(TokenizeError { offset: 3 }));
}

#[test]
fn unicode_identifiers_and_punct() {
    assert_eq!(
        tokenize("größe = π → λ").unwrap(),
        vec![
            Ident("größe"),
            Punct('='),
            Ident("π"),
            Punct('→'),
            Ident("λ")
        ]
    );
}

#[test]
fn empty_and_blank_input() {
    assert!(tokenize("").unwrap().is_empty());
    assert!(tokenize(" \n\t ").unwrap().is_empty());
}

#[test]
fn empty_string_literal() {
    assert_eq!(tokenize("\"\"").unwrap(), vec![Str("")]);
}
