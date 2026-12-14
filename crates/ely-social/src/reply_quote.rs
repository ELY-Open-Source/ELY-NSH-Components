//! 1852 ReplyQuote: the message a reply answers, quoted on a rail above it with its author, and a key that jumps to the original or clears it while writing. (compose 514165b9)

use ely_nsh_base::{BlockquoteVariant, ButtonVariant, IconButtonVariant, IconGlyph, Size, StackVariant, blockquote, button, icon_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReplyQuote`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReplyQuoteProps {
    /// Who wrote the quoted message.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// The quoted message.
    #[prop(default)]
    pub quote: Prop<SharedString>,
    /// A rail or a mark.
    #[prop(default)]
    pub variant: Prop<ReplyQuoteVariant>,
}

/// The looks of [`ReplyQuote`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReplyQuoteVariant {
    /// A rail.
    #[default]
    Rail,
    /// A mark.
    Mark,
}

/// What a [`ReplyQuote`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReplyQuoteEvent {
    /// The quote was pressed.
    Jump,
    /// The quote was cleared.
    Clear,
}

/// the message a reply answers, quoted on a rail above it with its author, and a key that jumps to the original or clears it while writing.
#[component]
pub fn ReplyQuote(props: ReplyQuoteProps, cx: Scope<ReplyQuoteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            blockquote().cite(props.author)
                                .text(Prop::bind(move || props.quote.with(|q| SharedString::from(q.chars().take(120).collect::<String>()))))
                                .variant(Prop::bind(move || match props.variant.get() { ReplyQuoteVariant::Rail => BlockquoteVariant::Rail, ReplyQuoteVariant::Mark => BlockquoteVariant::Mark }))
                        )
                        .child(
                            button().label(copy::RQ_JUMP()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(ReplyQuoteEvent::Jump))
                        )
                )
                .child(
                    icon_button().glyph(IconGlyph::Close).label(copy::RQ_CLEAR()).variant(IconButtonVariant::Close).size(Size::Small).on_press(move || cx.emit(ReplyQuoteEvent::Clear))
                )
        })
    })
}
