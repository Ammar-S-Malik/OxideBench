//! Undo/redo history over any state, driven by commands that return their
//! own inverse.

/// A change to `S`. Applying it returns the command that undoes it.
pub trait Command<S>: Sized {
    fn apply(self, state: &mut S) -> Self;
}

pub struct History<S, C> {
    state: S,
    /// Each entry is a group of inverses, in the order they were made.
    undo: Vec<Vec<C>>,
    redo: Vec<Vec<C>>,
    limit: usize,
}

impl<S, C: Command<S>> History<S, C> {
    /// Keeps at most `limit` undo steps (the oldest are forgotten).
    ///
    /// # Panics
    /// If `limit` is 0.
    pub fn new(state: S, limit: usize) -> Self {
        assert!(limit > 0, "limit must be at least 1");
        Self {
            state,
            undo: Vec::new(),
            redo: Vec::new(),
            limit,
        }
    }

    pub fn state(&self) -> &S {
        &self.state
    }

    pub fn into_state(self) -> S {
        self.state
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn push_undo(&mut self, group: Vec<C>) {
        if group.is_empty() {
            return;
        }
        if self.undo.len() == self.limit {
            self.undo.remove(0);
        }
        self.undo.push(group);
    }

    /// Applies one command as its own undo step and clears the redo stack.
    pub fn run(&mut self, cmd: C) {
        let inverse = cmd.apply(&mut self.state);
        self.redo.clear();
        self.push_undo(vec![inverse]);
    }

    /// Runs several commands as one undo step. If `f` returns `Err`, every
    /// command it ran is undone (newest first), nothing is recorded, and
    /// the error is returned.
    ///
    /// # Errors
    /// Whatever `f` returns.
    pub fn transaction<R, E>(
        &mut self,
        f: impl FnOnce(&mut Transaction<'_, S, C>) -> Result<R, E>,
    ) -> Result<R, E> {
        let mut tx = Transaction {
            state: &mut self.state,
            inverses: Vec::new(),
        };
        match f(&mut tx) {
            Ok(r) => {
                let group = tx.inverses;
                if !group.is_empty() {
                    self.redo.clear();
                }
                self.push_undo(group);
                Ok(r)
            }
            Err(e) => {
                let Transaction { state, inverses } = tx;
                for inv in inverses.into_iter().rev() {
                    let _ = inv.apply(state);
                }
                Err(e)
            }
        }
    }

    /// Undoes the latest step. Returns false if there is nothing to undo.
    pub fn undo(&mut self) -> bool {
        let Some(group) = self.undo.pop() else {
            return false;
        };
        let mut redo: Vec<C> = group
            .into_iter()
            .rev()
            .map(|inv| inv.apply(&mut self.state))
            .collect();
        redo.reverse();
        self.redo.push(redo);
        true
    }

    /// Redoes the latest undone step. Returns false if there is none.
    pub fn redo(&mut self) -> bool {
        let Some(group) = self.redo.pop() else {
            return false;
        };
        let undo: Vec<C> = group
            .into_iter()
            .map(|cmd| cmd.apply(&mut self.state))
            .collect();
        self.push_undo(undo);
        true
    }
}

/// Lets a transaction run commands and read the state.
pub struct Transaction<'a, S, C> {
    state: &'a mut S,
    inverses: Vec<C>,
}

impl<S, C: Command<S>> Transaction<'_, S, C> {
    pub fn run(&mut self, cmd: C) {
        let inverse = cmd.apply(self.state);
        self.inverses.push(inverse);
    }

    pub fn state(&self) -> &S {
        self.state
    }
}
