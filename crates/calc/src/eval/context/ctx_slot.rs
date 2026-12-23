//! The context an evaluator works in: lent to it by its caller, or its own.

use crate::eval::context::eval_ctx::EvalCtx;

/// The context an evaluator works in: lent to it by its caller, or its own.
pub(crate) enum CtxSlot<'c> {
    Lent(&'c mut EvalCtx),
    Own(Box<EvalCtx>),
}

impl std::ops::Deref for CtxSlot<'_> {
    type Target = EvalCtx;

    fn deref(&self) -> &EvalCtx {
        match self {
            CtxSlot::Lent(ctx) => ctx,
            CtxSlot::Own(ctx) => ctx,
        }
    }
}

impl std::ops::DerefMut for CtxSlot<'_> {
    fn deref_mut(&mut self) -> &mut EvalCtx {
        match self {
            CtxSlot::Lent(ctx) => ctx,
            CtxSlot::Own(ctx) => ctx,
        }
    }
}
