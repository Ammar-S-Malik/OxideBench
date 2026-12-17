# An iterator extension trait

Finish `src/lib.rs`: an extension trait `IterExt` that every iterator gets
through a blanket impl, and the three adapter types it returns. Standard
library only, no `unsafe`. Keep every public name and signature.

**`chunked(n)` → `Chunked<I>`** yields `Vec`s of `n` consecutive items; the
last one may be shorter. Panics if `n == 0`.

- `size_hint`: the inner bounds divided by `n`, rounded up.
- `ExactSizeIterator` when `I: ExactSizeIterator`.
- `DoubleEndedIterator` when `I: DoubleEndedIterator + ExactSizeIterator`.
  From the back, the first chunk is the short one (if any), so the chunks are
  the same as from the front: `1..8` in chunks of 3 gives `[7]`, then
  `[4, 5, 6]`, then `[1, 2, 3]`, and mixing `next` and `next_back` never
  gives overlapping or reshaped chunks.

**`interleave(other)` → `Interleave<I, J>`** alternates items, starting
with `self`. When one side runs out, the rest of the other follows.

- `size_hint`: the sum of both sides' bounds (upper bound `None` on
  overflow).
- `FusedIterator`: after returning `None` once it always returns `None`, even
  if the inner iterators aren't fused.

**`dedup_by_key(f)` → `DedupByKey<I, F, K>`** drops items whose key
`f(&item)` equals the key of the item just before it (consecutive
duplicates only).

- `size_hint`: lower bound 1 if the inner lower bound is above 0, else 0;
  same upper bound as the inner iterator.

All three adapters implement `Clone` when their parts are `Clone` (and `Debug`
is not required).
