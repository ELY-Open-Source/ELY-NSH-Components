//! MaskedInput: digits laid into a pattern (`##/##/####`) as they are typed, in monospace.

use nsh_base::theme;
use nsh_core::{element::input, prelude::*};

use super::{
    adapt::touch_height,
    form_field::named,
    resolve,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size, WEIGHT_VALUE, focus_ring},
    typography::label,
};
use crate::headless::{mask, motion::QUICK_MS};

/// The look of a [`MaskedInput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MaskedInputVariant {
    /// A hairline frame; the frame lights in the accent once every slot is filled.
    #[default]
    Default,
}

/// The props of [`MaskedInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MaskedInputProps {
    /// The name above it, uppercased; also what screen readers call the field.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The formatted text; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The pattern: `#` takes a digit, other characters are separators.
    #[prop(default)]
    pub pattern: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MaskedInputVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Read only and dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`MaskedInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MaskedInputEvent {
    /// The formatted text changed.
    Change(SharedString),
    /// Every slot is filled: the formatted text.
    Complete(SharedString),
    /// Return was pressed in it: the formatted text.
    Submit(SharedString),
}

/// Height, padding and text size of each step.
fn metrics(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Small => (32.0, 8.0, 12.0),
        Size::Default => (40.0, 12.0, 14.0),
        Size::Large => (48.0, 16.0, 16.0),
    }
}

/// A field that formats as it is typed: each change is read against the formatted value, literals appear as the digits reach them.
#[component]
pub fn MaskedInput(props: MaskedInputProps, cx: Scope<MaskedInputEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let metric = move || metrics(props.size.get());
    let filled = move || {
        let pattern = props.pattern.get();
        mask::digits_of(&pattern, &props.value.get())
            .is_ok_and(|d| !d.is_empty() && mask::complete(&pattern, &d))
    };
    let field = input()
        .value(move || props.value.get().to_string())
        .placeholder(move || mask::hint(&props.pattern.get()))
        .placeholder_color(move || resolve(theme().muted_foreground))
        .caret_color(move || resolve(theme().primary))
        .optional_label(move || Some(spoken()))
        .keyboard_type(KeyboardType::Number)
        .auto_correct(false)
        .max_length(move || props.pattern.get().chars().count() as u32)
        .readonly(props.disabled)
        .disabled(props.disabled)
        .font_family(FONT_MONO.family)
        .tabular_nums()
        .font_weight(WEIGHT_VALUE)
        .text_size(move || px(metric().2))
        .text_color(move || theme().foreground)
        .h(move || px(touch_height(metric().0)))
        .px(move || px(metric().1))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || {
            if filled() {
                theme().primary
            } else {
                theme().border
            }
        })
        .bg(move || theme().background)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_colors()
        .duration(QUICK_MS)
        .focus(focus_ring)
        .on_submit(move |_: &str| cx.emit(MaskedInputEvent::Submit(props.value.get_untracked())))
        .on_change(move |typed: &str| {
            let pattern = props.pattern.get_untracked();
            let digits = match mask::edit(&pattern, &props.value.get_untracked(), typed) {
                Ok(digits) => digits,
                Err(e) => {
                    log::error!(target: "ely_nsh::mask", "the value passed in is not formatted: {e}");
                    return;
                }
            };
            let value = mask::format(&pattern, &digits);
            cx.emit(MaskedInputEvent::Change(value.clone().into()));
            if mask::complete(&pattern, &digits) {
                cx.emit(MaskedInputEvent::Complete(value.into()));
            }
        });
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(field)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::tokens::GRID;

    #[test]
    fn metrics_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let (height, pad, _) = metrics(size);
            assert_eq!([height % GRID.0, pad % GRID.0], [0.0, 0.0]);
        }
    }
}
