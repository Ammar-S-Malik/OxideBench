use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

/// Resolves to both outputs once both futures have finished.
pub struct Join<A: Future, B: Future> {
    _todo: PhantomData<(A, B)>,
}

pub fn join<A: Future, B: Future>(a: A, b: B) -> Join<A, B> {
    let _ = (a, b);
    todo!()
}

impl<A: Future, B: Future> Future for Join<A, B> {
    type Output = (A::Output, B::Output);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let _ = (self, cx);
        todo!()
    }
}

/// Resolves to every output, in the original order.
pub struct JoinAll<F: Future> {
    _todo: PhantomData<F>,
}

pub fn join_all<F: Future>(futures: Vec<F>) -> JoinAll<F> {
    let _ = futures;
    todo!()
}

impl<F: Future> Future for JoinAll<F> {
    type Output = Vec<F::Output>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let _ = (self, cx);
        todo!()
    }
}

/// Runs `future` to completion on the current thread.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let _ = future;
    todo!()
}
