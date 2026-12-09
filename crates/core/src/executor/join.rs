/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use core::future::Future;
use core::mem;
use core::pin::Pin;
use core::task::{Context, Poll};

#[doc(hidden)]
pub enum MaybeDone<F: Future> {
    Future(F),
    Done(F::Output),
    Taken,
}

impl<F: Future> MaybeDone<F> {
    pub fn new(future: F) -> Self {
        Self::Future(future)
    }

    /// Whether it is done.
    pub fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> bool {
        let this = unsafe { self.get_unchecked_mut() };
        if let Self::Future(future) = this {
            match unsafe { Pin::new_unchecked(future) }.poll(cx) {
                Poll::Ready(output) => *this = Self::Done(output),
                Poll::Pending => return false,
            }
        }
        true
    }

    pub fn take(self: Pin<&mut Self>) -> F::Output {
        let this = unsafe { self.get_unchecked_mut() };
        assert!(matches!(this, Self::Done(_)), "the future of `join!` is not done");
        match mem::replace(this, Self::Taken) {
            Self::Done(output) => output,
            _ => unreachable!(),
        }
    }
}

/// Awaits all the futures at once, in the future that calls it, and returns
/// their outputs as a tuple: `let (a, b) = join!(f(), g());`.
// Each future is found in the tuple by a pattern of as many `_` as there are
// futures before it, since `macro_rules!` cannot count to make indices.
#[doc(hidden)]
#[macro_export]
macro_rules! __join {
    () => {
        compile_error!("no futures to join")
    };
    (@{ ($($count:tt)*) $(($($skip:tt)*) $future:expr,)* } $next:expr, $($rest:expr,)*) => {
        $crate::__join!(@{ ($($count)* _) $(($($skip)*) $future,)* ($($count)*) $next, } $($rest,)*)
    };
    (@{ ($($count:tt)*) $(($($skip:tt)*) $future:expr,)* }) => {{
        let mut futures = ::core::pin::pin!(($($crate::executor::MaybeDone::new($future),)*));
        ::core::future::poll_fn(|cx| {
            let mut done = true;
            $(
                let ($($skip,)* future, ..) = unsafe { futures.as_mut().get_unchecked_mut() };
                done &= unsafe { ::core::pin::Pin::new_unchecked(future) }.poll(cx);
            )*
            if done { ::core::task::Poll::Ready(()) } else { ::core::task::Poll::Pending }
        })
        .await;
        ($({
            let ($($skip,)* future, ..) = unsafe { futures.as_mut().get_unchecked_mut() };
            unsafe { ::core::pin::Pin::new_unchecked(future) }.take()
        },)*)
    }};
    ($($future:expr),+ $(,)?) => {
        $crate::__join!(@{ () } $($future,)+)
    };
}
