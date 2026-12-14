//! 0951 TeachingWhiteboard: the shared board: who is drawing on it, the board pages as dots, the canvas with its tools and a pinned prompt, and keys to add a page, save it or hand it out. (compose 0ca0a536)

use ely_nsh_base::{AvatarGroupVariant, PageDotsVariant, Size, StackVariant, WhiteboardCanvasVariant, avatar_group, button_group, page_dots, stack, whiteboard_canvas};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TeachingWhiteboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TeachingWhiteboardProps {
    /// The prompt pinned to the board.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// Who is drawing.
    #[prop(default)]
    pub editors: Prop<Vec<SharedString>>,
    /// How many board pages there are.
    #[prop(default)]
    pub pages: Prop<u32>,
    /// Dotted or ruled board.
    #[prop(default)]
    pub variant: Prop<TeachingWhiteboardVariant>,
}

/// The looks of [`TeachingWhiteboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TeachingWhiteboardVariant {
    /// A dotted board.
    #[default]
    Dots,
    /// A ruled board.
    Ruled,
}

/// What a [`TeachingWhiteboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TeachingWhiteboardEvent {
    /// Another page was opened.
    #[args(page)]
    Page(u32),
    /// Add page (0), save (1) or hand out (2) was pressed.
    #[args(key)]
    Action(u32),
}

/// the shared board: who is drawing on it, the board pages as dots, the canvas with its tools and a pinned prompt, and keys to add a page, save it or hand it out.
#[component]
pub fn TeachingWhiteboard(props: TeachingWhiteboardProps, cx: Scope<TeachingWhiteboardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let page = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar_group().names(props.editors).label(copy::TW_EDITORS()).max(4).overflow(copy::TW_OVERFLOW()).more(copy::TW_MORE()).variant(AvatarGroupVariant::Stack).size(Size::Small)
                        )
                        .child(
                            page_dots().total(props.pages).value(Prop::bind(move || page.get())).label(copy::TW_PAGES()).item_label(copy::TW_PAGE()).variant(PageDotsVariant::Dots)
                                .on_change(move |i: &u32| { page.set(*i); cx.emit(TeachingWhiteboardEvent::Page(*i)) })
                        )
                )
                .child(
                    whiteboard_canvas().label(copy::TW_LABEL()).tools(split(copy::TW_TOOLS())).names(split(copy::TW_TOOL_NAMES())).labels(split(copy::TW_WORDS())).note(props.prompt)
                        .variant(Prop::bind(move || match props.variant.get() { TeachingWhiteboardVariant::Dots => WhiteboardCanvasVariant::Dots, TeachingWhiteboardVariant::Ruled => WhiteboardCanvasVariant::Ruled }))
                )
                .child(
                    button_group().label(copy::TW_ACTIONS()).items(split(copy::TW_KEYS())).size(Size::Small).on_press(move |i: &u32| cx.emit(TeachingWhiteboardEvent::Action(*i)))
                )
        })
    })
}
