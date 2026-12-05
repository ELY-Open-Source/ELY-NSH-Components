//! Checkbox: one on/off choice with its label; ToggleChip is its latching-chip alias.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    form_field::named,
    glyph::{Glyph, paint},
    resolve,
    tokens::{FONT_SANS, LINE, RADIUS, Size, WEIGHT_BODY, focus_ring},
};
use crate::{alias, headless::motion::QUICK_MS};

/// The look of a [`Checkbox`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CheckboxVariant {
    /// A hairline box before the label; checked fills it with the accent and a check.
    #[default]
    Default,
    /// A hairline chip holding the label whose edge and text take the accent while on (ToggleChip).
    Chip,
}

/// The props of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// The text after the box; also what screen readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// On or off; the app owns it and hears `onChange`.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<CheckboxVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// A press (or Space) asks for the other state.
    #[args(checked)]
    Change(bool),
}

/// Box side and text size per step.
pub(crate) fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (12.0, 12.0),
        Size::Default => (16.0, 14.0),
        Size::Large => (20.0, 16.0),
    }
}

/// The box: hairline while off, the accent with a check while on, a dash while mixed.
pub(crate) fn mark(
    checked: impl Fn() -> bool + Copy + 'static,
    mixed: impl Fn() -> bool + Copy + 'static,
    size: Prop<Size>,
) -> View {
    let side = move || metrics(size.get()).0;
    view()
        .size(move || px(side()))
        .rounded(px(2.0))
        .border(LINE)
        .border_color(move || {
            if checked() || mixed() {
                theme().primary
            } else {
                theme().muted_foreground
            }
        })
        .bg(move || {
            if checked() || mixed() {
                theme().primary
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .transition_colors()
        .duration(QUICK_MS)
        .child(
            canvas(move || {
                let glyph = if mixed() { Glyph::Minus } else { Glyph::Check };
                paint(glyph, side(), resolve(theme().primary_foreground))
            })
            .size(move || px(side()))
            .opacity(move || if checked() || mixed() { 1.0_f32 } else { 0.0 })
            .transition_opacity()
            .duration(QUICK_MS),
        )
}

/// A labelled box on NSH's checkbox (Space toggles, screen readers hear checked or mixed).
pub(crate) fn check_row(
    name: impl Fn() -> SharedString + Copy + 'static,
    checked: impl Fn() -> bool + Copy + 'static,
    mixed: impl Fn() -> bool + Copy + 'static,
    size: Prop<Size>,
    disabled: Prop<bool>,
    on_change: impl Fn(bool) + 'static,
) -> nsh_base::CheckboxElement {
    let face = nsh_base::checkbox()
        .checked(checked)
        .indeterminate(mixed)
        .disabled(disabled)
        .accessibility_label(move || Some(name()))
        .on_change(move |next: &bool| on_change(*next))
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .opacity(move || if disabled.get() { 0.4_f32 } else { 1.0 })
        .focus(focus_ring)
        .child(mark(checked, mixed, size))
        .child(
            text(name)
                .font_family(FONT_SANS.family)
                .font_weight(WEIGHT_BODY)
                .text_size(move || px(metrics(size.get()).1))
                .text_color(move || theme().foreground),
        );
    touch_target(face)
}

/// One box and its label, or a latching chip.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let change = move |next: bool| cx.emit(CheckboxEvent::Change(next));
    if props.variant.get_untracked() == CheckboxVariant::Default {
        return check_row(
            spoken,
            move || props.checked.get(),
            || false,
            props.size,
            props.disabled,
            change,
        )
        .into_element();
    }
    let on = move || props.checked.get();
    let text_size = move || px(metrics(props.size.get()).1);
    let chip = nsh_base::checkbox()
        .checked(on)
        .disabled(props.disabled)
        .accessibility_label(move || Some(spoken()))
        .on_change(move |next: &bool| change(*next))
        .h(move || px(metrics(props.size.get()).1 * 2.0 + 4.0))
        .px(px(12.0))
        .items_center()
        .justify_center()
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || {
            if on() {
                theme().primary
            } else {
                theme().border
            }
        })
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.border_color(move || theme().muted_foreground))
        .focus(focus_ring)
        .child(
            text(props.label)
                .font_family(FONT_SANS.family)
                .font_weight(WEIGHT_BODY)
                .text_size(text_size)
                .text_color(move || {
                    if on() {
                        theme().primary
                    } else {
                        theme().muted_foreground
                    }
                }),
        );
    touch_target(chip).into_element()
}

alias!(
    Checkbox,
    CheckboxVariant::Chip,
    #[doc = "One latching chip: its edge and text take the accent while on."]
    ToggleChip
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(metrics(size).0 % 4.0, 0.0);
        }
    }
}
