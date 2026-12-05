//! HoldButton: a destructive action that confirms only when held until its bar fills.

use nsh_base::theme;
use nsh_core::{TransformKind, TransformOrigin, prelude::*};

use super::{
    adapt::touch_target,
    button::metrics,
    tokens::{FONT_SANS, LABEL_TRACKING, LINE, RADIUS, Size, WEIGHT_LABEL, focus_inset},
};
use crate::copy;
use crate::headless::{motion::QUICK_MS, press::HoldModel};

/// The look of a [`HoldButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HoldButtonVariant {
    /// A hairline frame; the accent fills it from the left.
    #[default]
    Default,
    /// The accent fills a 2pt bar under the label only.
    Bar,
}

/// The props of [`HoldButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoldButtonProps {
    /// The text on it, uppercased; also what screen readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HoldButtonVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`HoldButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HoldButtonEvent {
    /// The hold ran to the end.
    Confirm,
}

/// Press and hold: the fill runs while a pointer, Enter or Space is held and confirms at the end; a screen-reader activation runs it, a second one cancels.
#[component]
pub fn HoldButton(props: HoldButtonProps, cx: Scope<HoldButtonEvent>) -> impl IntoElement {
    let hold = HoldModel::default();
    let metric = move || metrics(props.size.get());
    let confirm = move || cx.emit(HoldButtonEvent::Confirm);
    let bar = move || props.variant.get() == HoldButtonVariant::Bar;
    let fill = view()
        .absolute()
        .left_0()
        .bottom_0()
        .w_full()
        .h(move || px(if bar() { 2.0 } else { metric().0 }))
        .bg(move || theme().primary)
        .opacity(move || if bar() { 1.0_f32 } else { 0.24 })
        .transform_origin(TransformOrigin {
            x: px(0.0).into(),
            y: percentage(0.5).into(),
            z: px(0.0),
        })
        .bind_transform(
            TransformKind::ScaleX,
            &hold.fill.interpolate(&[0.0, 1.0], &[0.0, 1.0]),
        );
    let face = nsh_base::button()
        .disabled(props.disabled)
        .accessibility_label(move || Some(format!("{}, {}", props.label.get(), copy::HOLD).into()))
        .on_press_down(move || {
            if !props.disabled.get_untracked() {
                hold.press_down(confirm);
            }
        })
        .on_press_up(move || hold.release())
        .on_press(move || hold.press(confirm))
        .flex_row()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .h(move || px(metric().0))
        .px(move || px(metric().1))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.border_color(move || theme().foreground))
        .focus(|s| focus_inset(s, theme().ring))
        .child(fill)
        .child(
            text(props.label)
                .font_family(FONT_SANS.family)
                .uppercase()
                .font_weight(WEIGHT_LABEL)
                .text_size(move || px(metric().2))
                .letter_spacing(move || px(metric().2 * LABEL_TRACKING))
                .text_color(move || theme().foreground),
        );
    touch_target(face)
}
