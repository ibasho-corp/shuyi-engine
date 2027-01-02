//! The functions a list takes: [`PartFn`] and [`CheckFn`], for one to eight
//! parts as arguments.

use core::any::Any;

use super::{PartType, Values};
use crate::bundle::Bundle;
use crate::error::ContentError;
use crate::prelude::*;

/// A function that loads a part: `fn(&Bundle, &A, &B, …) -> Out`, with none
/// to eight parts as arguments. Every such function and closure is one (a
/// closure names its arguments' types); nothing else implements it. `M` is
/// the function's shape, which the compiler finds.
pub trait PartFn<M>: Send + Sync + 'static {
    /// What the function gives.
    type Out;

    /// The parts it reads.
    #[doc(hidden)]
    fn reads() -> Vec<PartType>;

    /// What it gives, or `None` when a part it reads has no value.
    #[doc(hidden)]
    fn call(&self, bundle: &Bundle, values: &Values) -> Option<Self::Out>;
}

/// A function that checks parts against each other: `fn(&A, &B, …) ->
/// Vec<ContentError>`, with one to eight parts as arguments. Every such
/// function and closure is one; nothing else implements it. `M` is the
/// function's shape, which the compiler finds.
pub trait CheckFn<M>: Send + Sync + 'static {
    /// The parts it reads.
    #[doc(hidden)]
    fn reads() -> Vec<PartType>;

    /// What it finds, or `None` when a part it reads has no value.
    #[doc(hidden)]
    fn call(&self, values: &Values) -> Option<Vec<ContentError>>;
}

impl<F, Out> PartFn<fn(&Bundle) -> Out> for F
where
    F: Fn(&Bundle) -> Out + Send + Sync + 'static,
{
    type Out = Out;

    fn reads() -> Vec<PartType> {
        Vec::new()
    }

    fn call(&self, bundle: &Bundle, _values: &Values) -> Option<Out> {
        Some(self(bundle))
    }
}

/// Both traits for the functions of the parts named.
macro_rules! functions_of {
    ($($part:ident)+) => {
        impl<F, Out, $($part),+> PartFn<fn(&Bundle, $(&$part),+) -> Out> for F
        where
            F: Fn(&Bundle, $(&$part),+) -> Out + Send + Sync + 'static,
            $($part: Any,)+
        {
            type Out = Out;

            fn reads() -> Vec<PartType> {
                vec![$(PartType::of::<$part>()),+]
            }

            fn call(&self, bundle: &Bundle, values: &Values) -> Option<Out> {
                Some(self(bundle, $(values.get::<$part>()?),+))
            }
        }

        impl<F, $($part),+> CheckFn<fn($(&$part),+)> for F
        where
            F: Fn($(&$part),+) -> Vec<ContentError> + Send + Sync + 'static,
            $($part: Any,)+
        {
            fn reads() -> Vec<PartType> {
                vec![$(PartType::of::<$part>()),+]
            }

            fn call(&self, values: &Values) -> Option<Vec<ContentError>> {
                Some(self($(values.get::<$part>()?),+))
            }
        }
    };
}

functions_of!(P1);
functions_of!(P1 P2);
functions_of!(P1 P2 P3);
functions_of!(P1 P2 P3 P4);
functions_of!(P1 P2 P3 P4 P5);
functions_of!(P1 P2 P3 P4 P5 P6);
functions_of!(P1 P2 P3 P4 P5 P6 P7);
functions_of!(P1 P2 P3 P4 P5 P6 P7 P8);
