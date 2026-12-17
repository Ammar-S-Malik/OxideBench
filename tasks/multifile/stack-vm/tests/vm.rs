// OXIDEBENCH-CANARY-a97ee90d645dcfaf877a93cc6a10bb36
use stack_vm::{AsmError, AsmErrorKind, Instr, Token, VmError, assemble, run, tokenize_line};

fn exec(src: &str) -> Result<Vec<i64>, VmError> {
    let program = assemble(src).expect("assembles");
    run(&program, 10_000).map(|m| m.output)
}

#[test]
fn tokens() {
    assert_eq!(
        tokenize_line("loop: PUSH -0x1F ; comment"),
        Ok(vec![
            Token::Label("loop".into()),
            Token::Op("push".into()),
            Token::Number(-31)
        ])
    );
    assert_eq!(
        tokenize_line("  jz   done"),
        Ok(vec![Token::Op("jz".into()), Token::Name("done".into())])
    );
    assert_eq!(
        tokenize_line("push +7"),
        Ok(vec![Token::Op("push".into()), Token::Number(7)])
    );
    assert_eq!(tokenize_line("; only a comment"), Ok(vec![]));
    assert_eq!(tokenize_line("end:"), Ok(vec![Token::Label("end".into())]));
    assert_eq!(tokenize_line("push 12x"), Err("12x".into()));
}

#[test]
fn arithmetic_and_stack_ops() {
    assert_eq!(exec("push 7\npush 3\nsub\nprint"), Ok(vec![4]));
    assert_eq!(
        exec("push 7\npush 2\ndiv\nprint\npush -7\npush 2\nmod\nprint"),
        Ok(vec![3, -1])
    );
    assert_eq!(exec("push 1\npush 2\nswap\nprint\nprint"), Ok(vec![1, 2]));
    assert_eq!(
        exec("push 1\npush 2\nover\nprint\nprint\nprint"),
        Ok(vec![1, 2, 1])
    );
    assert_eq!(exec("push 5\ndup\nmul\nprint"), Ok(vec![25]));
    let m = run(&assemble("push 1\npush 2\npop").unwrap(), 100).unwrap();
    assert_eq!(m.stack, [1]);
    assert_eq!(m.steps, 3);
}

#[test]
fn labels_jumps_and_loops() {
    let countdown = "
        push 3
    top:
        dup
        print
        push 1
        sub
        dup
        jnz top
        halt
        push 99
        print
    ";
    assert_eq!(exec(countdown), Ok(vec![3, 2, 1]));
    let skip = "push 0\njz over\npush 1\nprint\nover: push 2\nprint";
    assert_eq!(exec(skip), Ok(vec![2]));
    assert_eq!(assemble("jmp end\nend:\n"), Ok(vec![Instr::Jmp(1)]));
}

#[test]
fn calls_and_variables() {
    let src = "
        push 6
        store n
        call square
        load n
        print
        halt
    square:
        load n
        dup
        mul
        print
        ret
    ";
    assert_eq!(exec(src), Ok(vec![36, 6]));
    let nested = "call a\nhalt\na: call b\npush 1\nprint\nret\nb: push 2\nprint\nret";
    assert_eq!(exec(nested), Ok(vec![2, 1]));
}

#[test]
fn assembly_errors() {
    let e = |line, kind| Err::<Vec<Instr>, _>(AsmError { line, kind });
    assert_eq!(
        assemble("push 1\nfrob"),
        e(2, AsmErrorKind::UnknownOp("frob".into()))
    );
    assert_eq!(assemble("push"), e(1, AsmErrorKind::MissingOperand));
    assert_eq!(assemble("add 1"), e(1, AsmErrorKind::ExtraOperand));
    assert_eq!(assemble("push 1 2"), e(1, AsmErrorKind::ExtraOperand));
    assert_eq!(
        assemble("\n\njmp nowhere"),
        e(3, AsmErrorKind::UnknownLabel("nowhere".into()))
    );
    assert_eq!(
        assemble("x: push 1\nx: pop"),
        e(2, AsmErrorKind::DuplicateLabel("x".into()))
    );
    assert_eq!(
        assemble("push 0xZZ"),
        e(1, AsmErrorKind::BadNumber("0xZZ".into()))
    );
    assert_eq!(
        assemble("PUSH 1\nPrint"),
        Ok(vec![Instr::Push(1), Instr::Print])
    );
}

#[test]
fn runtime_errors() {
    assert_eq!(exec("push 1\nadd"), Err(VmError::StackUnderflow { pc: 1 }));
    assert_eq!(
        exec("push 1\npush 0\ndiv"),
        Err(VmError::DivideByZero { pc: 2 })
    );
    assert_eq!(
        exec("push 1\npush 0\nmod"),
        Err(VmError::DivideByZero { pc: 2 })
    );
    assert_eq!(
        exec("push 0x7FFFFFFFFFFFFFFF\npush 1\nadd"),
        Err(VmError::Overflow { pc: 2 })
    );
    assert_eq!(
        exec("push 1\nret"),
        Err(VmError::ReturnWithoutCall { pc: 1 })
    );
    assert_eq!(
        exec("load x"),
        Err(VmError::UnknownVariable {
            pc: 0,
            name: "x".into()
        })
    );
    assert_eq!(exec("swap"), Err(VmError::StackUnderflow { pc: 0 }));
    let forever = assemble("top: jmp top").unwrap();
    assert_eq!(run(&forever, 50), Err(VmError::StepLimit));
    let exact = assemble("push 1\npush 2\nadd").unwrap();
    assert_eq!(run(&exact, 3).map(|m| m.stack), Ok(vec![3]));
    assert_eq!(run(&exact, 2), Err(VmError::StepLimit));
}
