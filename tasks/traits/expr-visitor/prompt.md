# Visitors and folds for an expression tree

`src/lib.rs` defines an expression tree, a read-only `Visitor` trait and a
rebuilding `Fold` trait. Implement every function body marked `todo!()`:
the traits' default methods, the `walk` and `fold_children` helpers, and the
provided visitors and folds. Standard library only, no `unsafe`. Keep every
public name and signature (including which methods have defaults).

**Visitor.** A visitor that overrides nothing still visits every node, left
to right.
- `visit_expr`'s default calls `walk`. `walk` dispatches: `Num` to
  `visit_num`, `Var` to `visit_var`, `Let` to `visit_let`, `Call` to
  `visit_call`; `Neg` and `Bin` call `visit_expr` on their operand(s), left
  then right.
- `visit_num` and `visit_var` do nothing by default; `visit_call` visits
  each argument with `visit_expr`; `visit_let` visits the value, then the
  body, with `visit_expr`.
- `walk` must work for unsized visitors (`dyn Visitor`).

**Fold.** A fold that overrides nothing returns an equal expression.
- `fold_expr`'s default calls `fold_children`. `fold_children` folds a
  node's children with `fold_expr`, left to right, and rebuilds the node;
  numbers go through `fold_num`, variables through `fold_var`, and a `Bin`
  goes through `fold_bin` after both operands are folded. `fold_num`,
  `fold_var` and `fold_bin` rebuild the same node by default.

**Provided implementations.**
- `NodeCount` counts every node visited (each `Expr` value once).
- `free_vars` lists variables used where no enclosing `let` binds them, in
  first-use order without repeats. A `let`'s name is in scope in its body
  only, not in its value.
- `calls` lists called function names, outer before inner, left to right,
  with repeats.
- `ConstFold` folds bottom-up: `Bin` of two numbers becomes their result
  (but division by zero stays as it is); `Neg` of a number becomes the
  negated number; `x + 0`, `0 + x`, `x - 0`, `x * 1`, `1 * x` and `x / 1`
  become `x`. Nothing else is simplified (`0 - x` and `1 / x` stay).
- `Rename { from, to }` renames uses of `from` to `to`, except inside the
  body of a `let` that binds `from` (its value is still renamed).
