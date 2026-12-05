//! CopyButton: copies a value to the clipboard; its mark turns to a check while the copy is fresh.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    glyph::{Glyph, paint},
    resolve,
    tokens::{LINE, RADIUS, Size, focus_ring},
};
use crate::copy;
use crate::headless::{
    motion::{QUICK_MS, animate, ease_out},
    press::COPIED_MS,
};

/// The look of a [`CopyButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CopyButtonVariant {
    /// No frame until hovered.
    #[default]
    Default,
    /// A hairline frame.
    Outline,
}

/// The props of [`CopyButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CopyButtonProps {
    /// The text it copies.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// What screen readers say; "copy" when empty.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CopyButtonVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`CopyButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CopyButtonEvent {
    /// The value went to the clipboard.
    #[args(value)]
    Copy(SharedString),
}

fn sides(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (32.0, 12.0),
        Size::Default => (40.0, 16.0),
        Size::Large => (48.0, 20.0),
    }
}

/// A press copies `value`, says so to screen readers, and shows a check for a moment.
#[component]
pub fn CopyButton(props: CopyButtonProps, cx: Scope<CopyButtonEvent>) -> impl IntoElement {
    let copied = animated_value(0.0);
    let fresh = signal(0u32);
    let side = move || sides(props.size.get());
    let framed = move || props.variant.get() == CopyButtonVariant::Outline;
    let press = move || {
        let value = props.value.get_untracked();
        set_clipboard(value.to_string());
        announce_for_accessibility(copy::COPIED);
        log::info!(target: "ely_nsh::copy", "copied {} characters", value.chars().count());
        cx.emit(CopyButtonEvent::Copy(value));
        let mark = fresh.get_untracked() + 1;
        fresh.set(mark);
        animate(copied, 1.0, QUICK_MS, ease_out());
        set_timeout(std::time::Duration::from_millis(COPIED_MS), move || {
            if fresh.get_untracked() == mark {
                animate(copied, 0.0, QUICK_MS, ease_out());
            }
        });
    };
    let mark = |glyph: Glyph, shown: AnimatedNode| {
        canvas(move || paint(glyph, side().1, resolve(theme().foreground)))
            .absolute()
            .size(move || px(side().1))
            .bind_opacity(&shown)
    };
    let face = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || {
            let label = props.label.get();
            Some(if label.is_empty() {
                SharedString::from(copy::COPY)
            } else {
                label
            })
        })
        .on_press(press)
        .items_center()
        .justify_center()
        .size(move || px(side().0))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || {
            if framed() {
                theme().border
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_all()
        .duration(QUICK_MS)
        .hover(move |s| {
            if framed() {
                s.border_color(move || theme().foreground)
            } else {
                s.bg(move || theme().muted)
            }
        })
        .focus(focus_ring)
        .active(|s| s.translate_y(px(1.0)))
        .child(mark(
            Glyph::Copy,
            copied.interpolate(&[0.0, 1.0], &[1.0, 0.0]),
        ))
        .child(mark(
            Glyph::Check,
            copied.interpolate(&[0.0, 1.0], &[0.0, 1.0]),
        ));
    touch_target(face)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sides_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let (side, glyph) = sides(size);
            assert_eq!((side % 4.0, glyph % 4.0), (0.0, 0.0));
        }
    }
}
