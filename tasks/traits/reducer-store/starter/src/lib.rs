//! Composable reducers and a store that runs them.

use std::marker::PhantomData;

/// Updates a state in response to an action.
pub trait Reducer {
    type State;
    type Action;
    fn reduce(&self, state: &mut Self::State, action: &Self::Action);
}

/// Runs both reducers on the same action, each on its half of the state.
/// Runs the reducers in order on the same state.
/// A reducer made from a closure.
pub struct FromFn<S, A, F> {
    _todo: PhantomData<(F, fn(&mut S, &A))>,
}

#[must_use]
pub fn from_fn<S, A, F: Fn(&mut S, &A)>(f: F) -> FromFn<S, A, F> {
    let _ = f;
    todo!()
}

/// Lets a reducer of inner actions handle outer actions: `pick` turns an
/// outer action into an inner one, or `None` to ignore it.
pub struct OnActions<R, A, P> {
    _todo: PhantomData<(R, P, fn(&A))>,
}

/// Lets a reducer of part of a state run on a bigger state: `lens` returns
/// the part.
pub struct OnState<R, S, L> {
    _todo: PhantomData<(R, L, fn(&mut S))>,
}

/// Adapters available on every reducer.
pub trait ReducerExt: Reducer + Sized {
    fn on_actions<A, P>(self, pick: P) -> OnActions<Self, A, P>
    where
        P: Fn(&A) -> Option<Self::Action>,
    {
        let _ = pick;
        todo!()
    }

    fn on_state<S, L>(self, lens: L) -> OnState<Self, S, L>
    where
        L: Fn(&mut S) -> &mut Self::State,
    {
        let _ = lens;
        todo!()
    }
}

/// Holds a state and runs actions through a reducer.
pub struct Store<R: Reducer> {
    _todo: PhantomData<(R, R::State)>,
}

impl<R: Reducer> Store<R> {
    pub fn new(reducer: R, state: R::State) -> Self {
        let _ = (reducer, state);
        todo!()
    }

    pub fn state(&self) -> &R::State {
        todo!()
    }

    /// Actions dispatched so far.
    pub fn dispatched(&self) -> usize {
        todo!()
    }

    /// Calls `listener` with the new state after every dispatch.
    pub fn subscribe(&mut self, listener: impl FnMut(&R::State) + 'static) {
        let _ = listener;
        todo!()
    }

    pub fn dispatch(&mut self, action: &R::Action) {
        let _ = action;
        todo!()
    }

    pub fn dispatch_all<'a, I>(&mut self, actions: I)
    where
        I: IntoIterator<Item = &'a R::Action>,
        R::Action: 'a,
    {
        let _ = actions;
        todo!()
    }

    pub fn into_state(self) -> R::State {
        todo!()
    }
}

impl<R> Default for Store<R>
where
    R: Reducer + Default,
    R::State: Default,
{
    fn default() -> Self {
        todo!()
    }
}
