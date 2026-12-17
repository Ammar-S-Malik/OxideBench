//! Composable reducers and a store that runs them.

use std::marker::PhantomData;

/// Updates a state in response to an action.
pub trait Reducer {
    type State;
    type Action;
    fn reduce(&self, state: &mut Self::State, action: &Self::Action);
}

impl<R: Reducer + ?Sized> Reducer for &R {
    type State = R::State;
    type Action = R::Action;
    fn reduce(&self, state: &mut R::State, action: &R::Action) {
        (**self).reduce(state, action);
    }
}

impl<R: Reducer + ?Sized> Reducer for Box<R> {
    type State = R::State;
    type Action = R::Action;
    fn reduce(&self, state: &mut R::State, action: &R::Action) {
        (**self).reduce(state, action);
    }
}

/// Runs both reducers on the same action, each on its half of the state.
impl<A, R1, R2> Reducer for (R1, R2)
where
    R1: Reducer<Action = A>,
    R2: Reducer<Action = A>,
{
    type State = (R1::State, R2::State);
    type Action = A;
    fn reduce(&self, state: &mut Self::State, action: &A) {
        self.0.reduce(&mut state.0, action);
        self.1.reduce(&mut state.1, action);
    }
}

impl<A, R1, R2, R3> Reducer for (R1, R2, R3)
where
    R1: Reducer<Action = A>,
    R2: Reducer<Action = A>,
    R3: Reducer<Action = A>,
{
    type State = (R1::State, R2::State, R3::State);
    type Action = A;
    fn reduce(&self, state: &mut Self::State, action: &A) {
        self.0.reduce(&mut state.0, action);
        self.1.reduce(&mut state.1, action);
        self.2.reduce(&mut state.2, action);
    }
}

/// Runs the reducers in order on the same state.
impl<R: Reducer> Reducer for Vec<R> {
    type State = R::State;
    type Action = R::Action;
    fn reduce(&self, state: &mut R::State, action: &R::Action) {
        for r in self {
            r.reduce(state, action);
        }
    }
}

/// A reducer made from a closure.
pub struct FromFn<S, A, F> {
    f: F,
    _types: PhantomData<fn(&mut S, &A)>,
}

#[must_use]
pub fn from_fn<S, A, F: Fn(&mut S, &A)>(f: F) -> FromFn<S, A, F> {
    FromFn {
        f,
        _types: PhantomData,
    }
}

impl<S, A, F: Fn(&mut S, &A)> Reducer for FromFn<S, A, F> {
    type State = S;
    type Action = A;
    fn reduce(&self, state: &mut S, action: &A) {
        (self.f)(state, action);
    }
}

/// Lets a reducer of inner actions handle outer actions: `pick` turns an
/// outer action into an inner one, or `None` to ignore it.
pub struct OnActions<R, A, P> {
    inner: R,
    pick: P,
    _outer: PhantomData<fn(&A)>,
}

/// Lets a reducer of part of a state run on a bigger state: `lens` returns
/// the part.
pub struct OnState<R, S, L> {
    inner: R,
    lens: L,
    _outer: PhantomData<fn(&mut S)>,
}

impl<R, A, P> Reducer for OnActions<R, A, P>
where
    R: Reducer,
    P: Fn(&A) -> Option<R::Action>,
{
    type State = R::State;
    type Action = A;
    fn reduce(&self, state: &mut R::State, action: &A) {
        if let Some(inner) = (self.pick)(action) {
            self.inner.reduce(state, &inner);
        }
    }
}

impl<R, S, L> Reducer for OnState<R, S, L>
where
    R: Reducer,
    L: Fn(&mut S) -> &mut R::State,
{
    type State = S;
    type Action = R::Action;
    fn reduce(&self, state: &mut S, action: &R::Action) {
        self.inner.reduce((self.lens)(state), action);
    }
}

/// Adapters available on every reducer.
pub trait ReducerExt: Reducer + Sized {
    fn on_actions<A, P>(self, pick: P) -> OnActions<Self, A, P>
    where
        P: Fn(&A) -> Option<Self::Action>,
    {
        OnActions {
            inner: self,
            pick,
            _outer: PhantomData,
        }
    }

    fn on_state<S, L>(self, lens: L) -> OnState<Self, S, L>
    where
        L: Fn(&mut S) -> &mut Self::State,
    {
        OnState {
            inner: self,
            lens,
            _outer: PhantomData,
        }
    }
}

impl<R: Reducer> ReducerExt for R {}

type Listener<S> = Box<dyn FnMut(&S)>;

/// Holds a state and runs actions through a reducer.
pub struct Store<R: Reducer> {
    reducer: R,
    state: R::State,
    listeners: Vec<Listener<R::State>>,
    dispatched: usize,
}

impl<R: Reducer> Store<R> {
    pub fn new(reducer: R, state: R::State) -> Self {
        Self {
            reducer,
            state,
            listeners: Vec::new(),
            dispatched: 0,
        }
    }

    pub fn state(&self) -> &R::State {
        &self.state
    }

    /// Actions dispatched so far.
    pub fn dispatched(&self) -> usize {
        self.dispatched
    }

    /// Calls `listener` with the new state after every dispatch.
    pub fn subscribe(&mut self, listener: impl FnMut(&R::State) + 'static) {
        self.listeners.push(Box::new(listener));
    }

    pub fn dispatch(&mut self, action: &R::Action) {
        self.reducer.reduce(&mut self.state, action);
        self.dispatched += 1;
        for l in &mut self.listeners {
            l(&self.state);
        }
    }

    pub fn dispatch_all<'a, I>(&mut self, actions: I)
    where
        I: IntoIterator<Item = &'a R::Action>,
        R::Action: 'a,
    {
        for a in actions {
            self.dispatch(a);
        }
    }

    pub fn into_state(self) -> R::State {
        self.state
    }
}

impl<R> Default for Store<R>
where
    R: Reducer + Default,
    R::State: Default,
{
    fn default() -> Self {
        Self::new(R::default(), R::State::default())
    }
}
