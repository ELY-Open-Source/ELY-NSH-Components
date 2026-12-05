//! Badge: a short uppercase word in a hairline chip, outlined, filled with the accent, or on a muted ground.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::tokens::{FONT_SANS, LABEL_TRACKING, LINE, RADIUS, Size, TEXT_LABEL, WEIGHT_LABEL};

/// The look of a [`Badge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BadgeVariant {
    /// A hairline frame on the ground.
    #[default]
    Default,
    /// Filled with the accent.
    Solid,
    /// On the muted ground, no frame.
    Muted,
}

/// The props of [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// The word, uppercased.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Height and side padding.
pub fn chip(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (16.0, 4.0),
        Size::Default => (20.0, 8.0),
        Size::Large => (24.0, 8.0),
    }
}

/// Small uppercase label text on the chip; screen readers read the word.
#[component]
pub fn Badge(props: BadgeProps) -> impl IntoElement {
    let variant = move || props.variant.get();
    let metric = move || chip(props.size.get());
    view()
        .flex_row()
        .self_start()
        .items_center()
        .h(move || px(metric().0))
        .px(move || px(metric().1))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || match variant() {
            BadgeVariant::Default => theme().border,
            BadgeVariant::Solid => theme().primary,
            BadgeVariant::Muted => theme().secondary,
        })
        .bg(move || match variant() {
            BadgeVariant::Default => theme().background,
            BadgeVariant::Solid => theme().primary,
            BadgeVariant::Muted => theme().secondary,
        })
        .child(
            text(props.text)
                .font_family(FONT_SANS.family)
                .font_weight(WEIGHT_LABEL)
                .uppercase()
                .text_size(TEXT_LABEL)
                .letter_spacing(px(TEXT_LABEL.0 * LABEL_TRACKING))
                .text_color(move || match variant() {
                    BadgeVariant::Solid => theme().primary_foreground,
                    BadgeVariant::Default | BadgeVariant::Muted => theme().foreground,
                }),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chips_sit_on_the_grid() {
        for s in [Size::Small, Size::Default, Size::Large] {
            let (h, pad) = chip(s);
            assert_eq!((h % 4.0, pad % 4.0), (0.0, 0.0));
        }
    }
}
