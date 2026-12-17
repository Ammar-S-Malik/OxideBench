//! An expression tree with a read-only `Visitor`, a rebuilding `Fold`, and
//! default methods that do the walking.

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Bin(Box<Expr>, Op, Box<Expr>),
    /// `let name = value in body`
    Let(String, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

/// Visits an expression without changing it. Each `visit_*` method's
/// default walks into the children (left to right) through `walk`.
pub trait Visitor {
    fn visit_expr(&mut self, e: &Expr) {
        walk(self, e);
    }
    fn visit_num(&mut self, _n: f64) {}
    fn visit_var(&mut self, _name: &str) {}
    fn visit_call(&mut self, _name: &str, args: &[Expr]) {
        for a in args {
            self.visit_expr(a);
        }
    }
    fn visit_let(&mut self, _name: &str, value: &Expr, body: &Expr) {
        self.visit_expr(value);
        self.visit_expr(body);
    }
}

/// Dispatches `e` to the visitor's method for its kind; `Neg` and `Bin`
/// visit their operands with `visit_expr`.
pub fn walk<V: Visitor + ?Sized>(v: &mut V, e: &Expr) {
    match e {
        Expr::Num(n) => v.visit_num(*n),
        Expr::Var(name) => v.visit_var(name),
        Expr::Neg(inner) => v.visit_expr(inner),
        Expr::Bin(l, _, r) => {
            v.visit_expr(l);
            v.visit_expr(r);
        }
        Expr::Let(name, value, body) => v.visit_let(name, value, body),
        Expr::Call(name, args) => v.visit_call(name, args),
    }
}

/// Rebuilds an expression bottom-up. Each `fold_*` method's default
/// rebuilds the same node from folded children.
pub trait Fold {
    fn fold_expr(&mut self, e: Expr) -> Expr {
        fold_children(self, e)
    }
    fn fold_num(&mut self, n: f64) -> Expr {
        Expr::Num(n)
    }
    fn fold_var(&mut self, name: String) -> Expr {
        Expr::Var(name)
    }
    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr {
        Expr::Bin(Box::new(l), op, Box::new(r))
    }
}

/// Folds `e`'s children with `fold_expr`, then rebuilds it; numbers,
/// variables and binary nodes go through `fold_num`, `fold_var` and
/// `fold_bin` (after their operands are folded).
pub fn fold_children<F: Fold + ?Sized>(f: &mut F, e: Expr) -> Expr {
    match e {
        Expr::Num(n) => f.fold_num(n),
        Expr::Var(name) => f.fold_var(name),
        Expr::Neg(inner) => Expr::Neg(Box::new(f.fold_expr(*inner))),
        Expr::Bin(l, op, r) => {
            let l = f.fold_expr(*l);
            let r = f.fold_expr(*r);
            f.fold_bin(l, op, r)
        }
        Expr::Let(name, value, body) => {
            let value = f.fold_expr(*value);
            let body = f.fold_expr(*body);
            Expr::Let(name, Box::new(value), Box::new(body))
        }
        Expr::Call(name, args) => {
            Expr::Call(name, args.into_iter().map(|a| f.fold_expr(a)).collect())
        }
    }
}

/// Counts nodes of every kind.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct NodeCount(pub usize);

impl Visitor for NodeCount {
    fn visit_expr(&mut self, e: &Expr) {
        self.0 += 1;
        walk(self, e);
    }
}

/// Names of variables used but not bound by an enclosing `let`, in first-use
/// order without repeats. A `let`'s name is bound in its body only.
#[must_use]
pub fn free_vars(e: &Expr) -> Vec<String> {
    struct Free {
        bound: Vec<String>,
        out: Vec<String>,
    }
    impl Visitor for Free {
        fn visit_var(&mut self, name: &str) {
            if !self.bound.iter().any(|b| b == name) && !self.out.iter().any(|o| o == name) {
                self.out.push(name.to_string());
            }
        }
        fn visit_let(&mut self, name: &str, value: &Expr, body: &Expr) {
            self.visit_expr(value);
            self.bound.push(name.to_string());
            self.visit_expr(body);
            self.bound.pop();
        }
    }
    let mut v = Free {
        bound: Vec::new(),
        out: Vec::new(),
    };
    v.visit_expr(e);
    v.out
}

/// Names of called functions, in call order (outer calls first), repeats
/// kept.
#[must_use]
pub fn calls(e: &Expr) -> Vec<String> {
    struct Calls(Vec<String>);
    impl Visitor for Calls {
        fn visit_call(&mut self, name: &str, args: &[Expr]) {
            self.0.push(name.to_string());
            for a in args {
                self.visit_expr(a);
            }
        }
    }
    let mut v = Calls(Vec::new());
    v.visit_expr(e);
    v.0
}

/// Folds constant arithmetic: a `Bin` of two numbers becomes a number
/// (except division by zero), `Neg` of a number becomes a number, and
/// `x + 0`, `0 + x`, `x - 0`, `x * 1`, `1 * x` and `x / 1` become `x`.
#[derive(Debug, Default)]
pub struct ConstFold;

impl Fold for ConstFold {
    fn fold_expr(&mut self, e: Expr) -> Expr {
        match fold_children(self, e) {
            Expr::Neg(inner) => match *inner {
                Expr::Num(n) => Expr::Num(-n),
                other => Expr::Neg(Box::new(other)),
            },
            other => other,
        }
    }

    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr {
        match (l, op, r) {
            (Expr::Num(a), Op::Add, Expr::Num(b)) => Expr::Num(a + b),
            (Expr::Num(a), Op::Sub, Expr::Num(b)) => Expr::Num(a - b),
            (Expr::Num(a), Op::Mul, Expr::Num(b)) => Expr::Num(a * b),
            (Expr::Num(a), Op::Div, Expr::Num(b)) if b != 0.0 => Expr::Num(a / b),
            (x, Op::Add | Op::Sub, Expr::Num(0.0))
            | (Expr::Num(0.0), Op::Add, x)
            | (x, Op::Mul | Op::Div, Expr::Num(1.0))
            | (Expr::Num(1.0), Op::Mul, x) => x,
            (l, op, r) => Expr::Bin(Box::new(l), op, Box::new(r)),
        }
    }
}

/// Renames free uses of one variable; uses shadowed by a `let` of the same
/// name are left alone (the `let`'s value is still renamed).
#[derive(Debug)]
pub struct Rename {
    pub from: String,
    pub to: String,
}

impl Fold for Rename {
    fn fold_expr(&mut self, e: Expr) -> Expr {
        match e {
            Expr::Let(name, value, body) if name == self.from => {
                let value = self.fold_expr(*value);
                Expr::Let(name, Box::new(value), body)
            }
            other => fold_children(self, other),
        }
    }

    fn fold_var(&mut self, name: String) -> Expr {
        if name == self.from {
            Expr::Var(self.to.clone())
        } else {
            Expr::Var(name)
        }
    }
}
