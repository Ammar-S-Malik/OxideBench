# Undo and redo with commands that invert themselves

Implement `History<S, C>` and `Transaction` in `src/lib.rs`. A `Command`
changes the state and returns its own inverse (`apply(self, &mut S) ->
Self`); commands are moved, never cloned (`C` need not be `Clone`).
Standard library only, no `unsafe`, no `Rc`/`RefCell`. Keep every public
name and signature; replace the placeholder fields.

- `History::new(state, limit)` keeps at most `limit` undo steps, forgetting
  the oldest; it panics, with a message containing `limit`, if `limit` is 0.
  `state` and `into_state` give the current state.
- `run(cmd)` applies a command as one undo step and clears the redo stack.
- `transaction(f)` lets `f` run several commands through
  `Transaction::run` (and read the state with `Transaction::state`) as a
  single undo step. If `f` returns `Ok`, that step is recorded (and the redo
  stack cleared) unless no command was run; if it returns `Err`, every
  command it ran is undone, newest first, nothing is recorded, the redo
  stack is kept, and the error is returned.
- `undo` undoes the latest step (a transaction's commands newest first) and
  makes it redoable; `redo` re-applies the latest undone step, in the
  original order, and makes it undoable again. Each returns false when
  there is nothing to do. `can_undo`/`can_redo` report whether they would
  do anything.
