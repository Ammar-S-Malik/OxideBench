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
        let _ = e;
        todo!()
    }
    fn visit_num(&mut self, _n: f64) {}
    fn visit_var(&mut self, _name: &str) {}
    fn visit_call(&mut self, _name: &str, args: &[Expr]) {
        let _ = (_name, args);
        todo!()
    }
    fn visit_let(&mut self, _name: &str, value: &Expr, body: &Expr) {
        let _ = (_name, value, body);
        todo!()
    }
}

/// Dispatches `e` to the visitor's method for its kind; `Neg` and `Bin`
/// visit their operands with `visit_expr`.
pub fn walk<V: Visitor + ?Sized>(v: &mut V, e: &Expr) {
    let _ = (v, e);
    todo!()
}

/// Rebuilds an expression bottom-up. Each `fold_*` method's default
/// rebuilds the same node from folded children.
pub trait Fold {
    fn fold_expr(&mut self, e: Expr) -> Expr {
        let _ = e;
        todo!()
    }
    fn fold_num(&mut self, n: f64) -> Expr {
        let _ = n;
        todo!()
    }
    fn fold_var(&mut self, name: String) -> Expr {
        let _ = name;
        todo!()
    }
    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr {
        let _ = (l, op, r);
        todo!()
    }
}

/// Folds `e`'s children with `fold_expr`, then rebuilds it; numbers,
/// variables and binary nodes go through `fold_num`, `fold_var` and
/// `fold_bin` (after their operands are folded).
pub fn fold_children<F: Fold + ?Sized>(f: &mut F, e: Expr) -> Expr {
    let _ = (f, e);
    todo!()
}

/// Counts nodes of every kind.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct NodeCount(pub usize);

impl Visitor for NodeCount {
    fn visit_expr(&mut self, e: &Expr) {
        let _ = e;
        todo!()
    }
}

/// Names of variables used but not bound by an enclosing `let`, in first-use
/// order without repeats. A `let`'s name is bound in its body only.
#[must_use]
pub fn free_vars(e: &Expr) -> Vec<String> {
    let _ = e;
    todo!()
}

/// Names of called functions, in call order (outer calls first), repeats
/// kept.
#[must_use]
pub fn calls(e: &Expr) -> Vec<String> {
    let _ = e;
    todo!()
}

/// Folds constant arithmetic: a `Bin` of two numbers becomes a number
/// (except division by zero), `Neg` of a number becomes a number, and
/// `x + 0`, `0 + x`, `x - 0`, `x * 1`, `1 * x` and `x / 1` become `x`.
#[derive(Debug, Default)]
pub struct ConstFold;

impl Fold for ConstFold {
    fn fold_expr(&mut self, e: Expr) -> Expr {
        let _ = e;
        todo!()
    }

    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr {
        let _ = (l, op, r);
        todo!()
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
        let _ = e;
        todo!()
    }

    fn fold_var(&mut self, name: String) -> Expr {
        let _ = name;
        todo!()
    }
}
