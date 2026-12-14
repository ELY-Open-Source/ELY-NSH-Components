//! 1465 DrawOnFrame: drawing on a paused frame to show a note: the board with its tools and a key to attach the drawing to a comment. (compose dd463052)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, WhiteboardCanvasVariant, button, stack, whiteboard_canvas};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DrawOnFrame`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DrawOnFrameProps {
    /// A note pinned on the frame at first.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// Dotted or ruled board.
    #[prop(default)]
    pub variant: Prop<DrawOnFrameVariant>,
}

/// The looks of [`DrawOnFrame`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DrawOnFrameVariant {
    /// A dotted board.
    #[default]
    Dots,
    /// A ruled board.
    Ruled,
}

/// What a [`DrawOnFrame`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrawOnFrameEvent {
    /// The drawing changed: how many marks it holds.
    #[args(shapes)]
    Change(u32),
    /// Attach was pressed.
    #[args(shapes)]
    Attach(u32),
}

/// drawing on a paused frame to show a note: the board with its tools and a key to attach the drawing to a comment.
#[component]
pub fn DrawOnFrame(props: DrawOnFrameProps, cx: Scope<DrawOnFrameEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let marks = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    whiteboard_canvas().label(copy::DO_BOARD()).tools(split(copy::DO_TOOLS())).names(split(copy::DO_NAMES())).labels(split(copy::DO_WORDS())).note(props.note).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { DrawOnFrameVariant::Dots => WhiteboardCanvasVariant::Dots, DrawOnFrameVariant::Ruled => WhiteboardCanvasVariant::Ruled }))
                        .on_change(move |n: &u32| { marks.set(*n); cx.emit(DrawOnFrameEvent::Change(*n)) })
                )
                .child(
                    button().label(copy::DO_ATTACH()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(DrawOnFrameEvent::Attach(marks.get())))
                )
        })
    })
}
