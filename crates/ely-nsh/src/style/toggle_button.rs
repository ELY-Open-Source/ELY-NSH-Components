//! ToggleButton: a latching button whose LED shows whether it is on.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    button::metrics,
    tokens::{FONT_SANS, LABEL_TRACKING, LINE, RADIUS, Size, WEIGHT_LABEL, focus_ring},
};
use crate::headless::motion::{QUICK_MS, animate, ease_out};

const LED: f32 = 6.0;

/// The look of a [`ToggleButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ToggleButtonVariant {
    /// A hairline frame with the LED before the label.
    #[default]
    Default,
    /// No frame until hovered; the LED alone marks the state.
    Ghost,
}

/// The props of [`ToggleButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleButtonProps {
    /// The text on it, uppercased; also what screen readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// On or off; the app owns it and hears `onChange`.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ToggleButtonVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; dimmed, and screen readers say so.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`ToggleButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleButtonEvent {
    /// A press asks for the other state; the button shows the `pressed` the app passes back.
    #[args(pressed)]
    Change(bool),
}

/// A latching button: its LED lights in the accent while it is on.
#[component]
pub fn ToggleButton(props: ToggleButtonProps, cx: Scope<ToggleButtonEvent>) -> impl IntoElement {
    let lit = animated_value(if props.pressed.get_untracked() {
        1.0
    } else {
        0.0
    });
    effect(move || {
        animate(
            lit,
            if props.pressed.get() { 1.0 } else { 0.0 },
            QUICK_MS,
            ease_out(),
        );
    });
    let metric = move || metrics(props.size.get());
    let framed = move || props.variant.get() == ToggleButtonVariant::Default;
    let led = canvas(move || {
        let t = theme();
        let on = lit.interpolate_colors(
            &[0.0, 1.0],
            &[super::resolve(t.border), super::resolve(t.primary)],
        );
        Painter::new().fill_style(&on).fill_rect(0.0, 0.0, LED, LED)
    })
    .size(px(LED));
    let caption = text(props.label)
        .font_family(FONT_SANS.family)
        .uppercase()
        .font_weight(WEIGHT_LABEL)
        .text_size(move || px(metric().2))
        .letter_spacing(move || px(metric().2 * LABEL_TRACKING))
        .text_color(move || theme().foreground);
    let face = nsh_base::toggle()
        .pressed(props.pressed)
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .on_change(move |pressed: &bool| cx.emit(ToggleButtonEvent::Change(*pressed)))
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(move || px(metric().0))
        .px(move || px(metric().1))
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
        .child(led)
        .child(caption);
    touch_target(face)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_led_sits_on_the_half_grid() {
        assert_eq!(LED % 2.0, 0.0);
    }
}
