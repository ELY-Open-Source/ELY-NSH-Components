//! Button: a labelled press target in five looks; LinkButton, KeyCap and LoadingButton are its aliases.

use nsh_base::{Theme, theme};
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    glyph::{Glyph, paint},
    resolve,
    tokens::{FONT_MONO, FONT_SANS, LABEL_TRACKING, LINE, RADIUS, Size, WEIGHT_LABEL, focus_ring},
};
use crate::headless::{
    motion::QUICK_MS,
    press::{busy_cell, busy_phase},
};
use crate::{alias, copy};

/// The look of a [`Button`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ButtonVariant {
    /// A hairline frame on the ground.
    #[default]
    Default,
    /// Filled with the accent: the one main action of a view.
    Primary,
    /// No frame until hovered.
    Ghost,
    /// Accent text, no frame (LinkButton).
    Link,
    /// A keycap: square, monospace, pressed deeper (KeyCap).
    Key,
    /// No frame, a leading left chevron; the label defaults to Back (BackButton).
    Back,
}

/// The props of [`Button`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonProps {
    /// The text on it, uppercased; also what screen readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ButtonVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; dimmed, and screen readers say so.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its action is running: the label gives way to a pulse and presses wait (LoadingButton).
    #[prop(default)]
    pub busy: Prop<bool>,
}

/// The events of a [`Button`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonEvent {
    /// A tap, click, Return, Space or a screen reader's activation.
    Press,
}

/// Height, horizontal padding and label size of each step.
pub(crate) fn metrics(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Small => (32.0, 12.0, 10.0),
        Size::Default => (40.0, 24.0, 12.0),
        Size::Large => (48.0, 36.0, 14.0),
    }
}

/// The colors of a look at rest: ground, text, frame.
fn colors(t: &Theme, variant: ButtonVariant) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    match variant {
        ButtonVariant::Default | ButtonVariant::Key => (t.background, t.foreground, t.border),
        ButtonVariant::Primary => (t.primary, t.primary_foreground, t.primary),
        ButtonVariant::Ghost | ButtonVariant::Back => (
            AdaptiveColor::TRANSPARENT,
            t.foreground,
            AdaptiveColor::TRANSPARENT,
        ),
        ButtonVariant::Link => (
            AdaptiveColor::TRANSPARENT,
            t.primary,
            AdaptiveColor::TRANSPARENT,
        ),
    }
}

/// A press target with a label: it sinks while pressed, takes the ring color when focused, and pulses while busy.
#[component]
pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    let variant = move || props.variant.get();
    let metric = move || metrics(props.size.get());
    let idle = move || !props.disabled.get() && !props.busy.get();
    let depth = move || {
        if variant() == ButtonVariant::Key {
            2.0
        } else {
            1.0
        }
    };
    let words = move || {
        let label = props.label.get();
        if label.is_empty() && variant() == ButtonVariant::Back {
            SharedString::from(copy::NAV_BACK)
        } else {
            label
        }
    };
    let chevron = when(
        move || variant() == ButtonVariant::Back,
        move || {
            canvas(move || paint(Glyph::ChevronLeft, 16.0, resolve(theme().foreground)))
                .size(px(16.0))
                .accessibility_elements_hidden(true)
        },
    );
    let caption = text(words)
        .font_family(move || {
            if variant() == ButtonVariant::Key {
                FONT_MONO.family
            } else {
                FONT_SANS.family
            }
        })
        .uppercase()
        .truncate()
        .min_w(px(0.0))
        .font_weight(WEIGHT_LABEL)
        .text_size(move || px(metric().2))
        .letter_spacing(move || px(metric().2 * LABEL_TRACKING))
        .text_color(move || colors(&theme(), variant()).1)
        .opacity(move || if props.busy.get() { 0.0_f32 } else { 1.0 });
    let pulse = when(
        move || props.busy.get(),
        move || {
            let phase = busy_phase();
            (0..3).fold(
                view()
                    .absolute()
                    .inset_0()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap(px(4.0)),
                |row, i| {
                    row.child(
                        view()
                            .size(px(4.0))
                            .bg(move || colors(&theme(), variant()).1)
                            .bind_opacity(&busy_cell(&phase, i)),
                    )
                },
            )
        },
    );
    let face = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || {
            Some(if props.busy.get() {
                format!("{}, {}", words(), copy::BUSY).into()
            } else {
                words()
            })
        })
        .on_press(move || {
            if idle() {
                cx.emit(ButtonEvent::Press);
            }
        })
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .h(move || px(metric().0))
        .min_w(move || {
            if variant() == ButtonVariant::Key {
                px(metric().0)
            } else {
                px(0.0)
            }
        })
        .px(move || {
            if variant() == ButtonVariant::Link {
                px(0.0)
            } else {
                px(metric().1)
            }
        })
        .rounded(RADIUS)
        .border(LINE)
        .bg(move || colors(&theme(), variant()).0)
        .border_color(move || colors(&theme(), variant()).2)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_all()
        .duration(QUICK_MS)
        .hover(move |s| match variant() {
            ButtonVariant::Ghost | ButtonVariant::Back => s.bg(move || theme().muted),
            ButtonVariant::Link => s.underline(),
            _ => s.border_color(move || theme().foreground),
        })
        .focus(focus_ring)
        .active(move |s| s.translate_y(px(depth())))
        .child(chevron)
        .child(caption)
        .child(pulse);
    touch_target(face)
}

alias!(
    Button,
    ButtonVariant::Link,
    #[doc = "A button that reads as a link: accent text, no frame."]
    LinkButton
);
alias!(
    Button,
    ButtonVariant::Back,
    #[doc = "A back button: a left chevron and Back, no frame."]
    BackButton
);
alias!(
    Button,
    ButtonVariant::Key,
    #[doc = "A keycap: a square monospace key that sinks deeper when pressed."]
    KeyCap
);
alias!(
    Button,
    ButtonVariant::Default,
    #[doc = "A button whose `busy` swaps the label for a pulse while its action runs."]
    LoadingButton
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::adapt::TOUCH_TARGET;

    #[test]
    fn metrics_sit_on_the_grid_and_padding_is_one_and_a_half_regular() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let (h, pad, _) = metrics(size);
            assert_eq!((h % 4.0, pad % 4.0), (0.0, 0.0), "{size:?}");
        }
        assert_eq!(metrics(Size::Default).1, 16.0 * 1.5);
        assert!(metrics(Size::Large).0 >= TOUCH_TARGET.0);
    }

    #[test]
    fn only_the_primary_look_fills_with_the_accent() {
        let t = Theme::default();
        let accent = t.primary;
        for variant in [
            ButtonVariant::Default,
            ButtonVariant::Ghost,
            ButtonVariant::Link,
            ButtonVariant::Key,
        ] {
            assert_ne!(colors(&t, variant).0, accent, "{variant:?}");
        }
        assert_eq!(colors(&t, ButtonVariant::Primary).0, accent);
    }
}
