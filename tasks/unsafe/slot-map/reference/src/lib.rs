//! A generational slot map: stable keys, O(1) insert/remove/lookup, and
//! stale keys that can never reach a value inserted later.

use std::mem::MaybeUninit;

/// A key into a [`SlotMap`]. Keys from a removed entry never match again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    index: u32,
    generation: u32,
}

struct Slot<T> {
    /// Odd while the slot holds a value, even while it is free.
    generation: u32,
    /// Next free slot when this one is free.
    next_free: u32,
    value: MaybeUninit<T>,
}

impl<T> Slot<T> {
    fn occupied(&self) -> bool {
        self.generation % 2 == 1
    }
}

const NONE: u32 = u32::MAX;

pub struct SlotMap<T> {
    slots: Vec<Slot<T>>,
    free_head: u32,
    len: usize,
}

impl<T> Default for SlotMap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> SlotMap<T> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            free_head: NONE,
            len: 0,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Number of slots, used or free.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// Inserts a value, reusing the most recently freed slot if any.
    ///
    /// # Panics
    /// If more than `u32::MAX - 1` slots would be needed.
    pub fn insert(&mut self, value: T) -> Key {
        self.len += 1;
        if self.free_head != NONE {
            let index = self.free_head;
            let slot = &mut self.slots[index as usize];
            self.free_head = slot.next_free;
            slot.generation = slot.generation.wrapping_add(1);
            slot.value.write(value);
            return Key {
                index,
                generation: slot.generation,
            };
        }
        let index = u32::try_from(self.slots.len())
            .ok()
            .filter(|&i| i != NONE)
            .expect("too many slots");
        self.slots.push(Slot {
            generation: 1,
            next_free: NONE,
            value: MaybeUninit::new(value),
        });
        Key {
            index,
            generation: 1,
        }
    }

    fn slot(&self, key: Key) -> Option<&Slot<T>> {
        self.slots
            .get(key.index as usize)
            .filter(|s| s.occupied() && s.generation == key.generation)
    }

    #[must_use]
    pub fn contains(&self, key: Key) -> bool {
        self.slot(key).is_some()
    }

    #[must_use]
    pub fn get(&self, key: Key) -> Option<&T> {
        // SAFETY: occupied slots hold an initialized value.
        self.slot(key).map(|s| unsafe { s.value.assume_init_ref() })
    }

    pub fn get_mut(&mut self, key: Key) -> Option<&mut T> {
        let slot = self.slots.get_mut(key.index as usize)?;
        if !slot.occupied() || slot.generation != key.generation {
            return None;
        }
        // SAFETY: occupied slots hold an initialized value.
        Some(unsafe { slot.value.assume_init_mut() })
    }

    /// Mutable references to two different entries at once. `None` if
    /// either key is stale or both are the same.
    pub fn get2_mut(&mut self, a: Key, b: Key) -> Option<(&mut T, &mut T)> {
        if a.index == b.index || !self.contains(a) || !self.contains(b) {
            return None;
        }
        let base = self.slots.as_mut_ptr();
        // SAFETY: both indices are in bounds, occupied and different, so the
        // two references point at different initialized values.
        unsafe {
            let pa = (*base.add(a.index as usize)).value.assume_init_mut();
            let pb = (*base.add(b.index as usize)).value.assume_init_mut();
            Some((pa, pb))
        }
    }

    pub fn remove(&mut self, key: Key) -> Option<T> {
        self.slot(key)?;
        let slot = &mut self.slots[key.index as usize];
        slot.generation = slot.generation.wrapping_add(1);
        slot.next_free = self.free_head;
        self.free_head = key.index;
        self.len -= 1;
        // SAFETY: the slot was occupied; it is now marked free, so the value
        // is read exactly once.
        Some(unsafe { slot.value.assume_init_read() })
    }

    /// Keeps only the entries for which `keep` returns true.
    pub fn retain(&mut self, mut keep: impl FnMut(Key, &mut T) -> bool) {
        for i in 0..self.slots.len() {
            let slot = &mut self.slots[i];
            if !slot.occupied() {
                continue;
            }
            let key = Key {
                index: u32::try_from(i).expect("fits"),
                generation: slot.generation,
            };
            // SAFETY: occupied.
            let v = unsafe { slot.value.assume_init_mut() };
            if !keep(key, v) {
                drop(self.remove(key));
            }
        }
    }

    /// Entries in slot order.
    pub fn iter(&self) -> impl Iterator<Item = (Key, &T)> + '_ {
        self.slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.occupied())
            .map(|(i, s)| {
                let key = Key {
                    index: u32::try_from(i).expect("fits"),
                    generation: s.generation,
                };
                // SAFETY: occupied.
                (key, unsafe { s.value.assume_init_ref() })
            })
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Key, &mut T)> + '_ {
        self.slots.iter_mut().enumerate().filter_map(|(i, s)| {
            if !s.occupied() {
                return None;
            }
            let key = Key {
                index: u32::try_from(i).expect("fits"),
                generation: s.generation,
            };
            // SAFETY: occupied.
            Some((key, unsafe { s.value.assume_init_mut() }))
        })
    }

    /// Removes everything; old keys become stale.
    pub fn clear(&mut self) {
        self.retain(|_, _| false);
    }
}

impl<T> Drop for SlotMap<T> {
    fn drop(&mut self) {
        for s in &mut self.slots {
            if s.occupied() {
                // SAFETY: occupied, and the map is going away.
                unsafe { s.value.assume_init_drop() };
            }
        }
    }
}

impl<T: Clone> Clone for SlotMap<T> {
    fn clone(&self) -> Self {
        let slots = self
            .slots
            .iter()
            .map(|s| Slot {
                generation: s.generation,
                next_free: s.next_free,
                value: if s.occupied() {
                    // SAFETY: occupied.
                    MaybeUninit::new(unsafe { s.value.assume_init_ref() }.clone())
                } else {
                    MaybeUninit::uninit()
                },
            })
            .collect();
        Self {
            slots,
            free_head: self.free_head,
            len: self.len,
        }
    }
}
