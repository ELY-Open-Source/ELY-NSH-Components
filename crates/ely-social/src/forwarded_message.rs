//! 1853 ForwardedMessage: a message passed on from another chat: a forwarded tag with where it came from, the original author and text on a frame, and how many times it has travelled. (compose 514165b9)

use ely_nsh_base::{BadgeVariant, CaptionVariant, FrameVariant, IconGlyph, IconVariant, Size, StackVariant, TextVariant, badge, caption, frame, icon, label, spacer, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ForwardedMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ForwardedMessageProps {
    /// The chat it came from.
    #[prop(default)]
    pub origin: Prop<SharedString>,
    /// Who first wrote it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// The message.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// How many times it has been forwarded.
    #[prop(default)]
    pub hops: Prop<u32>,
    /// A bracket or ruler frame.
    #[prop(default)]
    pub variant: Prop<ForwardedMessageVariant>,
}

/// The looks of [`ForwardedMessage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ForwardedMessageVariant {
    /// A bracket frame.
    #[default]
    Bracket,
    /// A ruler frame.
    Ruler,
}

/// a message passed on from another chat: a forwarded tag with where it came from, the original author and text on a frame, and how many times it has travelled.
#[component]
pub fn ForwardedMessage(props: ForwardedMessageProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = dynamic(move || if props.hops.get() > 1 { badge().label(SharedString::from(copy::FW_MANY().replace("{n}", &props.hops.get().to_string()))).variant(BadgeVariant::Outline).size(Size::Small).into_element() } else { spacer().into_element() });
            frame().tag(copy::FW_TAG())
                .variant(Prop::bind(move || match props.variant.get() { ForwardedMessageVariant::Bracket => FrameVariant::Bracket, ForwardedMessageVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    icon().glyph(IconGlyph::Reply).variant(IconVariant::Muted).size(Size::Small)
                                )
                                .child(
                                    caption().text(Prop::bind(move || SharedString::from(copy::FW_FROM().replace("{chat}", &props.origin.get())))).variant(CaptionVariant::Note)
                                )
                        )
                        .child(
                            label().text(props.author)
                        )
                        .child(
                            text().text(props.text).variant(TextVariant::Body)
                        )
                        .child(
                            shown
                        )
                )
        })
    })
}
