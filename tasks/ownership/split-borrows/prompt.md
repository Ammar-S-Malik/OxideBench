# Borrow parts of a game world

Finish the methods of `World` in `src/lib.rs`. Several of them need mutable
access to two players, or to one player while reading others. Do it with
borrows: no cloning of `Player` or `Item` values, no `unsafe`, and no
`RefCell`, `Cell`, `Rc` or other interior mutability. Standard library only.
Keep every public name, field and signature.

- `pair_mut(i, j)`: mutable references to players `i` and `j`, in that order.
  `None` if `i == j` or either index is out of range.
- `give(from, item, to)`: moves the item at index `item` of player `from`'s
  inventory to the end of player `to`'s. Errors, changing nothing:
  `SamePlayer` if `from == to`, `NoPlayer(index)` for a bad player index
  (`from` is checked first), `NoItem` for a bad item index.
- `attack(attacker, defender)`: lowers the defender's `hp` by the attacker's
  strongest item's `power` (1 if the attacker has no items) and returns the
  defender's new `hp`. `None`, changing nothing, if the indices are equal or
  out of range.
- `rally()`: every player with `hp > 0` gains `hp` equal to the number of
  *other* players with `hp > 0`, all counted before anyone heals.
- `items_named_mut(name)`: mutable references to every item with that name,
  in player order, then inventory order.
- `strongest_item()`: the player and item with the highest `power`; the first
  one found wins a tie. `None` if nobody has items.
