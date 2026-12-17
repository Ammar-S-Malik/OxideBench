//! Undo/redo history over any state, driven by commands that return their
//! own inverse.

/// A change to `S`. Applying it returns the command that undoes it.
pub trait Command<S>: Sized {
    fn apply(self, state: &mut S) -> Self;
}

pub struct History<S, C> {
    _todo: std::marker::PhantomData<(S, C)>,
}

impl<S, C: Command<S>> History<S, C> {
    /// Keeps at most `limit` undo steps (the oldest are forgotten).
    ///
    /// # Panics
    /// If `limit` is 0.
    pub fn new(state: S, limit: usize) -> Self {
        let _ = (state, limit);
        todo!()
    }

    pub fn state(&self) -> &S {
        todo!()
    }

    pub fn into_state(self) -> S {
        todo!()
    }

    pub fn can_undo(&self) -> bool {
        todo!()
    }

    pub fn can_redo(&self) -> bool {
        todo!()
    }

    /// Applies one command as its own undo step and clears the redo stack.
    pub fn run(&mut self, cmd: C) {
        let _ = cmd;
        todo!()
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
        let _ = f;
        todo!()
    }

    /// Undoes the latest step. Returns false if there is nothing to undo.
    pub fn undo(&mut self) -> bool {
        todo!()
    }

    /// Redoes the latest undone step. Returns false if there is none.
    pub fn redo(&mut self) -> bool {
        todo!()
    }
}

/// Lets a transaction run commands and read the state.
pub struct Transaction<'a, S, C> {
    _todo: std::marker::PhantomData<(&'a mut S, C)>,
}

impl<S, C: Command<S>> Transaction<'_, S, C> {
    pub fn run(&mut self, cmd: C) {
        let _ = cmd;
        todo!()
    }

    pub fn state(&self) -> &S {
        todo!()
    }
}
