# A `state_machine!` macro

Write a `macro_rules!` macro `state_machine!` in `src/lib.rs`, exported with
`#[macro_export]`, that defines a finite state machine from a transition
table. No external crates, no proc macros, no `unsafe`. Keep the
`InvalidTransition` type the starter defines; the generated code must refer to
it so the macro works from other crates.

```rust
state_machine! {
    /// Attributes are applied to the machine struct.
    #[derive(Clone)]
    pub machine Door(DoorState, DoorEvent) {
        states: [Closed, Open, Locked],
        events: [Push, Pull, Lock, Unlock],
        initial: Closed,
        transitions: {
            Closed + Pull => Open,
            Open + Push => Closed,
            Closed + Lock => Locked,
            Locked + Unlock => Closed,
        },
    }
}
```

The macro must accept any visibility, attributes on the machine, trailing
commas in every list, an empty `transitions: {}` table, and more than one
machine in the same module. For the example it generates:

- `enum DoorState { Closed, Open, Locked }` and
  `enum DoorEvent { Push, Pull, Lock, Unlock }`, both deriving
  `Clone, Copy, Debug, PartialEq, Eq, Hash`, with the machine's visibility.
- `struct Door`, with the user's attributes, and:
  - `Door::new()` in the `initial` state, and `Default` doing the same;
  - `state(&self) -> DoorState`;
  - `fire(&mut self, event) -> Result<DoorState, InvalidTransition<DoorState, DoorEvent>>`:
    if the table has a row for the current state and `event`, moves to its
    target and returns the new state. Otherwise returns
    `InvalidTransition { from, event }` and the state doesn't change. If the
    table has two rows for the same state and event, the first one wins;
  - `can_fire(&self, event) -> bool`;
  - `Door::transitions() -> &'static [(DoorState, DoorEvent, DoorState)]`, the
    table's rows in order.
