# Composable reducers

`src/lib.rs` has a `Reducer` trait (a state, an action type, and
`reduce(&self, &mut State, &Action)`), some adapter types, and a `Store`.
Implement everything marked `todo!()`, replace the placeholder fields, and
add the trait implementations listed below. Standard library only, no
`unsafe`. Keep every public name and signature; you may not add bounds that
would stop the uses described here.

**Implementations of `Reducer` to add**
- `&R` and `Box<R>` for any reducer `R`, sized or not (so
  `Box<dyn Reducer<State = S, Action = A>>` works), delegating to `R`.
- `(R1, R2)` and `(R1, R2, R3)` when all parts take the same action type:
  the state is the tuple of the parts' states, and each part reduces its
  own element, in order.
- `Vec<R>`: every reducer runs, in order, on the same state.
- `FromFn<S, A, F>` (made by `from_fn(f)`): calls `f(state, action)`.
- `OnActions` (made by `reducer.on_actions(pick)`): handles an outer action
  type by calling `pick(&outer)`; on `Some(inner)` the inner reducer runs
  with it, on `None` nothing happens. Its state is the inner state.
- `OnState` (made by `reducer.on_state(lens)`): runs the inner reducer on
  the part of a bigger state that `lens(&mut outer)` returns. Its action is
  the inner action.
- `ReducerExt` for every reducer.

**Store**
- `new(reducer, state)`; `state()`; `into_state()`; `Default` when the
  reducer and state are `Default`.
- `dispatch(&action)` reduces the state, counts the action (`dispatched()`)
  and then calls every listener added with `subscribe`, in order, with the
  new state. `dispatch_all` dispatches each action of an iterator of
  references in order.
