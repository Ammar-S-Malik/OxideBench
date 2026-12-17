use std::collections::HashMap;

use crate::asm::{Instr, Program};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmError {
    StackUnderflow { pc: usize },
    DivideByZero { pc: usize },
    Overflow { pc: usize },
    ReturnWithoutCall { pc: usize },
    UnknownVariable { pc: usize, name: String },
    StepLimit,
}

/// The machine's state after a run.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Machine {
    pub stack: Vec<i64>,
    pub vars: HashMap<String, i64>,
    /// Values printed, in order.
    pub output: Vec<i64>,
    /// Instructions executed.
    pub steps: usize,
}

/// Runs `program` from the first instruction until `halt` or running off
/// the end, executing at most `max_steps` instructions.
///
/// # Errors
/// The first runtime error; `StepLimit` if it would exceed `max_steps`.
pub fn run(program: &Program, max_steps: usize) -> Result<Machine, VmError> {
    let mut m = Machine::default();
    let mut calls: Vec<usize> = Vec::new();
    let mut pc = 0;
    while let Some(instr) = program.get(pc) {
        if m.steps == max_steps {
            return Err(VmError::StepLimit);
        }
        m.steps += 1;
        let mut next = pc + 1;
        let under = VmError::StackUnderflow { pc };
        match instr {
            Instr::Push(v) => m.stack.push(*v),
            Instr::Pop => {
                m.stack.pop().ok_or(under)?;
            }
            Instr::Dup => {
                let v = *m.stack.last().ok_or(under)?;
                m.stack.push(v);
            }
            Instr::Swap => {
                let n = m.stack.len();
                if n < 2 {
                    return Err(under);
                }
                m.stack.swap(n - 1, n - 2);
            }
            Instr::Over => {
                let n = m.stack.len();
                if n < 2 {
                    return Err(under);
                }
                m.stack.push(m.stack[n - 2]);
            }
            Instr::Add | Instr::Sub | Instr::Mul | Instr::Div | Instr::Mod => {
                let b = m.stack.pop().ok_or_else(|| under.clone())?;
                let a = m.stack.pop().ok_or(under)?;
                let r = match instr {
                    Instr::Add => a.checked_add(b),
                    Instr::Sub => a.checked_sub(b),
                    Instr::Mul => a.checked_mul(b),
                    Instr::Div | Instr::Mod if b == 0 => {
                        return Err(VmError::DivideByZero { pc });
                    }
                    Instr::Div => a.checked_div(b),
                    _ => a.checked_rem(b),
                };
                m.stack.push(r.ok_or(VmError::Overflow { pc })?);
            }
            Instr::Jmp(t) => next = *t,
            Instr::Jz(t) => {
                if m.stack.pop().ok_or(under)? == 0 {
                    next = *t;
                }
            }
            Instr::Jnz(t) => {
                if m.stack.pop().ok_or(under)? != 0 {
                    next = *t;
                }
            }
            Instr::Call(t) => {
                calls.push(pc + 1);
                next = *t;
            }
            Instr::Ret => next = calls.pop().ok_or(VmError::ReturnWithoutCall { pc })?,
            Instr::Load(name) => {
                let v = *m.vars.get(name).ok_or_else(|| VmError::UnknownVariable {
                    pc,
                    name: name.clone(),
                })?;
                m.stack.push(v);
            }
            Instr::Store(name) => {
                let v = m.stack.pop().ok_or(under)?;
                m.vars.insert(name.clone(), v);
            }
            Instr::Print => {
                let v = m.stack.pop().ok_or(under)?;
                m.output.push(v);
            }
            Instr::Halt => break,
        }
        pc = next;
    }
    Ok(m)
}
