//! 1960 PullQuote: a line lifted out of a story and set large between rules, with who said it and a key to share it. (compose 91068e5b)

use ely_nsh_base::{BlockquoteVariant, CopyButtonVariant, DividerVariant, IconButtonVariant, IconGlyph, Size, StackVariant, blockquote, copy_button, divider, icon_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PullQuote`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PullQuoteProps {
    /// The words.
    #[prop(default)]
    pub quote: Prop<SharedString>,
    /// Who said them.
    #[prop(default)]
    pub cite: Prop<SharedString>,
    /// A rail or a mark.
    #[prop(default)]
    pub variant: Prop<PullQuoteVariant>,
}

/// The looks of [`PullQuote`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PullQuoteVariant {
    /// A rail.
    #[default]
    Rail,
    /// A mark.
    Mark,
}

/// What a [`PullQuote`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PullQuoteEvent {
    /// The share key was pressed.
    Share,
}

/// a line lifted out of a story and set large between rules, with who said it and a key to share it.
#[component]
pub fn PullQuote(props: PullQuoteProps, cx: Scope<PullQuoteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    divider().variant(DividerVariant::Heavy)
                )
                .child(
                    blockquote().text(props.quote).cite(props.cite)
                        .variant(Prop::bind(move || match props.variant.get() { PullQuoteVariant::Rail => BlockquoteVariant::Rail, PullQuoteVariant::Mark => BlockquoteVariant::Mark }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            copy_button().value(props.quote).label(copy::PQ_COPY()).variant(CopyButtonVariant::Quiet).size(Size::Small)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::ArrowUpRight).label(copy::PQ_SHARE()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(PullQuoteEvent::Share))
                        )
                )
                .child(
                    divider().variant(DividerVariant::Rule)
                )
        })
    })
}
