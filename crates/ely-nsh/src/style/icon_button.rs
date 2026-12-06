//! IconButton: a square press target showing a glyph; FloatingActionButton and CloseButton are its aliases.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    glyph::{Glyph, paint},
    resolve,
    tokens::{LINE, RADIUS, RADIUS_LARGE, Size, focus_inset, focus_ring},
};
use crate::alias;
use crate::headless::motion::QUICK_MS;

/// The look of an [`IconButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IconButtonVariant {
    /// No frame until hovered.
    #[default]
    Default,
    /// A hairline frame.
    Outline,
    /// Filled with the accent and larger, for the one creating action of a screen (FloatingActionButton).
    Floating,
    /// The close mark, whatever `glyph` says (CloseButton).
    Close,
}

/// The props of [`IconButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconButtonProps {
    /// What it shows.
    #[prop(default)]
    pub glyph: Prop<Glyph>,
    /// What screen readers say; when empty, the glyph's action (Add, Close, Play…).
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<IconButtonVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; dimmed, and screen readers say so.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of an [`IconButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IconButtonEvent {
    /// A tap, click, Return, Space or a screen reader's activation.
    Press,
}

/// The side of the square and of its glyph.
fn sides(size: Size, variant: IconButtonVariant) -> (f32, f32) {
    let (side, glyph) = match size {
        Size::Small => (32.0, 12.0),
        Size::Default => (40.0, 16.0),
        Size::Large => (48.0, 20.0),
    };
    if variant == IconButtonVariant::Floating {
        (side + 16.0, glyph + 4.0)
    } else {
        (side, glyph)
    }
}

/// The ground, glyph and frame colors of a look at rest.
fn colors(variant: IconButtonVariant) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    let t = theme();
    match variant {
        IconButtonVariant::Default | IconButtonVariant::Close => (
            AdaptiveColor::TRANSPARENT,
            t.foreground,
            AdaptiveColor::TRANSPARENT,
        ),
        IconButtonVariant::Outline => (t.background, t.foreground, t.border),
        IconButtonVariant::Floating => (t.primary, t.primary_foreground, t.primary),
    }
}

/// A square press target: the glyph sinks while pressed and a ring shows around it when focused.
#[component]
pub fn IconButton(props: IconButtonProps, cx: Scope<IconButtonEvent>) -> impl IntoElement {
    let variant = move || props.variant.get();
    let side = move || sides(props.size.get(), variant());
    let glyph = move || match variant() {
        IconButtonVariant::Close => Glyph::Close,
        _ => props.glyph.get(),
    };
    let label = move || match props.label.get() {
        l if l.is_empty() => SharedString::from(glyph().name()),
        l => l,
    };
    let mark = canvas(move || paint(glyph(), side().1, resolve(colors(variant()).1)))
        .size(move || px(side().1));
    let face = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || Some(label()))
        .on_press(move || cx.emit(IconButtonEvent::Press))
        .items_center()
        .justify_center()
        .size(move || px(side().0))
        .rounded(move || {
            if variant() == IconButtonVariant::Floating {
                RADIUS_LARGE
            } else {
                RADIUS
            }
        })
        .border(LINE)
        .bg(move || colors(variant()).0)
        .border_color(move || colors(variant()).2)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_all()
        .duration(QUICK_MS)
        .hover(move |s| match variant() {
            IconButtonVariant::Floating => focus_inset(s, theme().primary_foreground),
            IconButtonVariant::Outline => s.border_color(move || theme().foreground),
            _ => s.bg(move || theme().muted),
        })
        .focus(focus_ring)
        .active(|s| s.translate_y(px(1.0)))
        .child(mark);
    touch_target(face)
}

alias!(
    IconButton,
    IconButtonVariant::Floating,
    #[doc = "The one creating action of a screen: an accent square above the content."]
    FloatingActionButton
);
alias!(
    IconButton,
    IconButtonVariant::Close,
    #[doc = "The close mark: dismisses the panel, sheet or tag it sits on."]
    CloseButton
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::adapt::TOUCH_TARGET;

    #[test]
    fn sides_sit_on_the_grid_and_the_floating_look_meets_the_touch_target() {
        for size in [Size::Small, Size::Default, Size::Large] {
            for variant in [IconButtonVariant::Default, IconButtonVariant::Floating] {
                let (side, glyph) = sides(size, variant);
                assert_eq!((side % 4.0, glyph % 4.0), (0.0, 0.0));
                assert!(glyph < side);
            }
            assert!(sides(size, IconButtonVariant::Floating).0 >= TOUCH_TARGET.0);
        }
    }
}
