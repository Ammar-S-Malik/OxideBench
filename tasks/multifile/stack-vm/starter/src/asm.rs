use std::collections::HashMap;

use crate::lexer::{Token, tokenize_line};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instr {
    Push(i64),
    Pop,
    Dup,
    Swap,
    Over,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Jmp(usize),
    Jz(usize),
    Jnz(usize),
    Call(usize),
    Ret,
    Load(String),
    Store(String),
    Print,
    Halt,
}

pub type Program = Vec<Instr>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AsmErrorKind {
    UnknownOp(String),
    BadNumber(String),
    MissingOperand,
    ExtraOperand,
    UnknownLabel(String),
    DuplicateLabel(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsmError {
    /// 1-based source line.
    pub line: usize,
    pub kind: AsmErrorKind,
}

enum Pending {
    Done(Instr),
    Jump(fn(usize) -> Instr, String),
}

/// Assembles source text: one instruction per line, optional `label:`
/// prefixes, `;` comments. Jump targets are label names.
///
/// # Errors
/// The first problem, with its line.
pub fn assemble(src: &str) -> Result<Program, AsmError> {
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut pending: Vec<(usize, Pending)> = Vec::new();
    for (n, line) in src.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let line_no = n + 1;
        let err = |kind| AsmError {
            line: line_no,
            kind,
        };
        let mut tokens = tokenize_line(line).map_err(|w| err(AsmErrorKind::BadNumber(w)))?;
        if let Some(Token::Label(name)) = tokens.first().cloned() {
            if labels.insert(name.clone(), pending.len()).is_some() {
                return Err(err(AsmErrorKind::DuplicateLabel(name)));
            }
            tokens.remove(0);
        }
        let Some(Token::Op(op)) = tokens.first().cloned() else {
            continue;
        };
        let operands = &tokens[1..];
        let instr = parse_instr(&op, operands).map_err(err)?;
        pending.push((line_no, instr));
    }
    pending
        .into_iter()
        .map(|(line, p)| match p {
            Pending::Done(i) => Ok(i),
            Pending::Jump(make, label) => labels.get(&label).map(|&at| make(at)).ok_or(AsmError {
                line,
                kind: AsmErrorKind::UnknownLabel(label),
            }),
        })
        .collect()
}

fn parse_instr(op: &str, operands: &[Token]) -> Result<Pending, AsmErrorKind> {
    let none = |i: Instr| {
        if operands.is_empty() {
            Ok(Pending::Done(i))
        } else {
            Err(AsmErrorKind::ExtraOperand)
        }
    };
    let name = || match operands {
        [Token::Name(n)] => Ok(n.clone()),
        [] => Err(AsmErrorKind::MissingOperand),
        [_] => Err(AsmErrorKind::BadNumber(format!("{:?}", operands[0]))),
        _ => Err(AsmErrorKind::ExtraOperand),
    };
    let jump = |make: fn(usize) -> Instr| name().map(|l| Pending::Jump(make, l));
    match op {
        "push" => match operands {
            [Token::Number(v)] => Ok(Pending::Done(Instr::Push(*v))),
            [] => Err(AsmErrorKind::MissingOperand),
            [Token::Name(w)] => Err(AsmErrorKind::BadNumber(w.clone())),
            _ => Err(AsmErrorKind::ExtraOperand),
        },
        "pop" => none(Instr::Pop),
        "dup" => none(Instr::Dup),
        "swap" => none(Instr::Swap),
        "over" => none(Instr::Over),
        "add" => none(Instr::Add),
        "sub" => none(Instr::Sub),
        "mul" => none(Instr::Mul),
        "div" => none(Instr::Div),
        "mod" => none(Instr::Mod),
        "ret" => none(Instr::Ret),
        "print" => none(Instr::Print),
        "halt" => none(Instr::Halt),
        "jmp" => jump(Instr::Jmp),
        "jz" => jump(Instr::Jz),
        "jnz" => jump(Instr::Jnz),
        "call" => jump(Instr::Call),
        "load" => name().map(|n| Pending::Done(Instr::Load(n))),
        "store" => name().map(|n| Pending::Done(Instr::Store(n))),
        other => Err(AsmErrorKind::UnknownOp(other.to_string())),
    }
}
