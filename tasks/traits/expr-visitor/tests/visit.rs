// OXIDEBENCH-CANARY-ee0d2c0ffb796e322a6d2574a15de397
use expr_visitor::{ConstFold, Expr, Fold, NodeCount, Op, Rename, Visitor, calls, free_vars, walk};

fn num(n: f64) -> Expr {
    Expr::Num(n)
}
fn var(s: &str) -> Expr {
    Expr::Var(s.into())
}
fn bin(l: Expr, op: Op, r: Expr) -> Expr {
    Expr::Bin(Box::new(l), op, Box::new(r))
}
fn neg(e: Expr) -> Expr {
    Expr::Neg(Box::new(e))
}
fn let_(n: &str, v: Expr, b: Expr) -> Expr {
    Expr::Let(n.into(), Box::new(v), Box::new(b))
}
fn call(n: &str, args: Vec<Expr>) -> Expr {
    Expr::Call(n.into(), args)
}

/// let x = a + 1 in f(x * b, g(y), -x)
fn sample() -> Expr {
    let_(
        "x",
        bin(var("a"), Op::Add, num(1.0)),
        call(
            "f",
            vec![
                bin(var("x"), Op::Mul, var("b")),
                call("g", vec![var("y")]),
                neg(var("x")),
            ],
        ),
    )
}

/// Records the order leaves are visited in, using only the defaults.
#[derive(Default)]
struct Leaves(Vec<String>);

impl Visitor for Leaves {
    fn visit_num(&mut self, n: f64) {
        self.0.push(n.to_string());
    }
    fn visit_var(&mut self, name: &str) {
        self.0.push(name.to_string());
    }
}

#[test]
fn default_visitor_walks_everything_left_to_right() {
    let mut v = Leaves::default();
    v.visit_expr(&sample());
    assert_eq!(v.0, ["a", "1", "x", "b", "y", "x"]);
    let mut v = Leaves::default();
    walk(&mut v, &num(4.0));
    assert_eq!(v.0, ["4"]);
}

#[test]
fn node_count() {
    let mut c = NodeCount::default();
    c.visit_expr(&sample());
    assert_eq!(c, NodeCount(12));
}

#[test]
fn overriding_one_method_keeps_the_rest() {
    /// Skips the bodies of lets, so only values are seen.
    struct ValuesOnly(Vec<String>);
    impl Visitor for ValuesOnly {
        fn visit_var(&mut self, name: &str) {
            self.0.push(name.into());
        }
        fn visit_let(&mut self, _name: &str, value: &Expr, _body: &Expr) {
            self.visit_expr(value);
        }
    }
    let mut v = ValuesOnly(Vec::new());
    v.visit_expr(&sample());
    assert_eq!(v.0, ["a"]);
    let mut v = ValuesOnly(Vec::new());
    v.visit_expr(&call("h", vec![sample(), var("z")]));
    assert_eq!(v.0, ["a", "z"]);
}

#[test]
fn visitors_work_through_dyn() {
    let mut boxed: Box<dyn Visitor> = Box::new(NodeCount::default());
    boxed.visit_expr(&neg(num(1.0)));
    walk(boxed.as_mut(), &var("q"));
}

#[test]
fn free_variables_and_calls() {
    assert_eq!(free_vars(&sample()), ["a", "b", "y"]);
    assert_eq!(
        free_vars(&let_("x", var("x"), var("x"))),
        ["x"],
        "value is outside the scope"
    );
    assert_eq!(
        free_vars(&bin(let_("t", num(1.0), var("t")), Op::Add, var("t"))),
        ["t"],
        "scope ends with the let"
    );
    assert_eq!(calls(&sample()), ["f", "g"]);
    assert_eq!(
        calls(&call(
            "a",
            vec![call("b", vec![call("c", vec![])]), call("b", vec![])]
        )),
        ["a", "b", "c", "b"]
    );
}

#[test]
fn default_fold_is_the_identity() {
    struct Id;
    impl Fold for Id {}
    assert_eq!(Id.fold_expr(sample()), sample());
}

#[test]
fn overriding_leaf_folds() {
    /// Doubles every number.
    struct Double;
    impl Fold for Double {
        fn fold_num(&mut self, n: f64) -> Expr {
            num(n * 2.0)
        }
    }
    assert_eq!(
        Double.fold_expr(call(
            "f",
            vec![neg(num(1.5)), bin(num(2.0), Op::Sub, var("v"))]
        )),
        call("f", vec![neg(num(3.0)), bin(num(4.0), Op::Sub, var("v"))])
    );
}

#[test]
fn constant_folding() {
    let e = bin(
        bin(num(2.0), Op::Mul, num(3.0)),
        Op::Add,
        neg(bin(num(1.0), Op::Add, num(1.0))),
    );
    assert_eq!(ConstFold.fold_expr(e), num(4.0));
    assert_eq!(
        ConstFold.fold_expr(bin(num(1.0), Op::Div, num(0.0))),
        bin(num(1.0), Op::Div, num(0.0))
    );
    let e = bin(
        bin(var("x"), Op::Mul, bin(num(3.0), Op::Sub, num(2.0))),
        Op::Add,
        num(0.0),
    );
    assert_eq!(ConstFold.fold_expr(e), var("x"));
    assert_eq!(
        ConstFold.fold_expr(bin(num(0.0), Op::Sub, var("x"))),
        bin(num(0.0), Op::Sub, var("x"))
    );
    assert_eq!(
        ConstFold.fold_expr(bin(num(1.0), Op::Div, var("x"))),
        bin(num(1.0), Op::Div, var("x"))
    );
    assert_eq!(ConstFold.fold_expr(neg(neg(num(2.0)))), num(2.0));
    assert_eq!(
        ConstFold.fold_expr(let_(
            "k",
            bin(num(1.0), Op::Mul, var("z")),
            call("f", vec![bin(num(0.0), Op::Add, var("k"))])
        )),
        let_("k", var("z"), call("f", vec![var("k")]))
    );
}

#[test]
fn renaming_respects_shadowing() {
    let mut r = Rename {
        from: "x".into(),
        to: "y".into(),
    };
    assert_eq!(
        r.fold_expr(bin(var("x"), Op::Add, let_("x", var("x"), var("x")))),
        bin(var("y"), Op::Add, let_("x", var("y"), var("x")))
    );
    assert_eq!(
        r.fold_expr(let_("z", var("x"), call("f", vec![var("x"), var("z")]))),
        let_("z", var("y"), call("f", vec![var("y"), var("z")]))
    );
}
