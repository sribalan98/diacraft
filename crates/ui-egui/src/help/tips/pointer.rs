//! The pointer's part of a tip's turn: a control's pointer and state while the pointer rests on it.

use egui::{Context, Id, Response};

use super::{Board, Input, REST, Shown, wake_after};

/// One control the pointer is over in a tip's turn: its response, key and pointer state.
pub(super) struct Control<'a> {
    pub(super) resp: &'a Response,
    pub(super) key: Id,
    pub(super) over: bool,
    pub(super) focused: bool,
    pub(super) blocked: bool,
}

/// The pointer resting on a control brings its tip up after [`REST`] seconds; leaving lets a shut tip come back.
pub(super) fn follow_pointer(ctx: &Context, board: &mut Board, control: Control<'_>, i: &Input, pass: u64) {
    let Control { resp, key, over, focused, blocked } = control;
    if !over {
        if board.waiting.is_some_and(|(id, _)| id == key) {
            board.waiting = None;
        }
        if board.shut == Some(key) && !focused {
            board.shut = None;
        }
        return;
    }
    if i.pressed {
        board.shut = Some(key);
    }
    if blocked || board.shut == Some(key) || board.shown.is_some_and(|s| s.id == key) {
        return;
    }
    let since = match board.waiting {
        Some((id, since)) if id == key => since,
        _ => {
            board.waiting = Some((key, i.now));
            i.now
        }
    };
    let rest = (i.now - since).min(i.still);
    if rest < REST {
        wake_after(ctx, REST - rest);
        return;
    }
    board.shown = Some(Shown { id: key, at: i.now, since: pass, seen: pass, keys: false, pointer: i.pointer, control: resp.rect, area: None });
    ctx.request_repaint();
}
