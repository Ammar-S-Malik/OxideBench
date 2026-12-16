# Bank transfers

Finish `Bank` in `src/lib.rs`. Accounts live in a single `Vec<Account>` and are
identified by their index.

- `open(owner, balance)` adds an account and returns its index.
- `get(id)` returns the account, or `None`.
- `transfer(from, to, amount)` moves `amount` from one account to another and
  records the change in both histories: `-amount` for the sender, `+amount`
  for the receiver. Checks, in this order:
  1. `from == to` → `Err(TransferError::SameAccount)`
  2. a missing account → `Err(TransferError::NoSuchAccount(id))`, checking
     `from` before `to`
  3. not enough money → `Err(TransferError::Insufficient { needed, available })`
  4. the receiver's balance would overflow `u64`, or `amount` does not fit in
     an `i64` history entry → `Err(TransferError::Overflow)`

  A failed transfer changes nothing.
- `two_richest_mut()` returns mutable references to the two accounts with the
  highest balances, richest first. Ties go to the lower index. Returns `None`
  if there are fewer than two accounts.

Keep the public types and signatures. Don't add `Clone`-and-write-back
workarounds that copy whole accounts. Use only the standard library and no
`unsafe`.
