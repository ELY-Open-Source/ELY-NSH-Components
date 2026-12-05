//! NumberField: a number typed or stepped in monospace; Stepper, CurrencyInput, PercentInput and UnitInput are its aliases.

use nsh_base::theme;
use nsh_core::prelude::*;

use nsh_core::element::is_desktop;

use super::{
    adapt::{TOUCH_TARGET, field_height},
    form_field::named,
    glyph::{Glyph, paint},
    resolve,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size},
    typography::label,
};
use crate::alias;
use crate::headless::{motion::QUICK_MS, number};

/// The look of a [`NumberField`]: its buttons and the sign around the number.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NumberFieldVariant {
    /// The number alone; Up and Down step it.
    #[default]
    Default,
    /// Minus and plus buttons on each side, the number centered (Stepper).
    Stepper,
    /// `unit` as a currency sign before the number (CurrencyInput).
    Currency,
    /// A percent sign after the number (PercentInput).
    Percent,
    /// `unit` after the number (UnitInput).
    Unit,
}

/// The props of [`NumberField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberFieldProps {
    /// The name above it, uppercased; also what screen readers call the field.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The number, or none for an empty field; the app owns it and hears `onChange`.
    pub value: Prop<Option<f64>>,
    /// The smallest value; steps stop at it, a typed value is held to it on leaving.
    pub min: Prop<Option<f64>>,
    /// The largest value.
    pub max: Prop<Option<f64>>,
    /// How far a step goes; Page Up and Page Down go ten.
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// The currency sign (CurrencyInput) or unit (UnitInput).
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NumberFieldVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`NumberField`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberFieldEvent {
    /// The number changed: typed, stepped, or held to the bounds; none while the field is empty.
    Change(Option<f64>),
    /// Return was pressed: the number, held to the bounds.
    Submit(Option<f64>),
}

/// Height, horizontal padding and text size of each step; NSH's classes for the field's text.
fn metrics(size: Size) -> (f32, f32, f32, &'static str) {
    match size {
        Size::Small => (32.0, 8.0, 12.0, "text-xs"),
        Size::Default => (40.0, 12.0, 14.0, "text-sm"),
        Size::Large => (48.0, 16.0, 16.0, "text-base"),
    }
}

/// The sign before and after the number.
fn signs(variant: NumberFieldVariant, unit: SharedString) -> (SharedString, SharedString) {
    match variant {
        NumberFieldVariant::Currency => (unit, SharedString::default()),
        NumberFieldVariant::Percent => (SharedString::default(), "%".into()),
        NumberFieldVariant::Unit => (SharedString::default(), unit),
        NumberFieldVariant::Default | NumberFieldVariant::Stepper => Default::default(),
    }
}

/// NSH's NumberInput owns typing, keys, its step buttons and the screen reader's steps; a Stepper shows those buttons, 44 pt wide off desktop, with a glyph over each that ignores pointers.
#[component]
pub fn NumberField(props: NumberFieldProps, cx: Scope<NumberFieldEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let metric = move || metrics(props.size.get());
    let stepper = move || props.variant.get() == NumberFieldVariant::Stepper;
    let sign = move |before: bool| {
        let content = move || {
            let (b, a) = signs(props.variant.get(), props.unit.get());
            if before { b } else { a }
        };
        when(
            move || !content().is_empty(),
            move || {
                text(content)
                    .font_family(FONT_MONO.family)
                    .text_size(move || px(metric().2))
                    .text_color(move || theme().muted_foreground)
            },
        )
    };
    let button = move || if is_desktop() { 40.0 } else { TOUCH_TARGET.0 };
    let face = move || {
        Some(SharedString::from(if stepper() {
            format!(
                "{} self-stretch rounded-sm transition-colors hover:bg-muted active:bg-muted",
                if is_desktop() { "w-10" } else { "w-11" }
            )
        } else {
            "hidden".to_owned()
        }))
    };
    let mark = move |up: bool| {
        let enabled = move || {
            number::can_step(
                props.value.get(),
                props.step.get(),
                props.min.get(),
                props.max.get(),
                up,
            )
        };
        let glyph = if up { Glyph::Plus } else { Glyph::Minus };
        view()
            .absolute()
            .top(px(0.0))
            .bottom(px(0.0))
            .w(move || px(button()))
            .map(|v| {
                if up {
                    v.right(px(0.0))
                } else {
                    v.left(px(0.0))
                }
            })
            .items_center()
            .justify_center()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .opacity(move || if enabled() { 1.0_f32 } else { 0.4 })
            .transition_opacity()
            .duration(QUICK_MS)
            .child(canvas(move || paint(glyph, 16.0, resolve(theme().foreground))).size(px(16.0)))
    };
    let field = nsh_base::number_input()
        .value(props.value)
        .min(props.min)
        .max(props.max)
        .step(props.step)
        .accessibility_label(move || Some(spoken()))
        .flex_row()
        .flex_1()
        .min_w_0()
        .self_stretch()
        .input_class(move || {
            let align = if stepper() {
                "text-center"
            } else {
                "text-right"
            };
            Some(SharedString::from(format!(
                "flex-1 min-w-0 bg-transparent font-mono tabular-nums text-foreground {} {align}",
                metric().3
            )))
        })
        .decrement_button_class(face)
        .increment_button_class(face)
        .on_change(move |v: &Option<f64>| cx.emit(NumberFieldEvent::Change(*v)))
        .on_submit(move |v: &Option<f64>| cx.emit(NumberFieldEvent::Submit(*v)));
    let frame = view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(move || px(field_height(metric().0)))
        .px(move || px(if stepper() { 0.0 } else { metric().1 }))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background)
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.border_color(move || theme().muted_foreground))
        .focus_within(|s| s.border_color(move || theme().ring))
        .relative()
        .child(sign(true))
        .child(field)
        .child(sign(false))
        .child(when(stepper, move || mark(false)))
        .child(when(stepper, move || mark(true)));
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(frame)
}

alias!(
    NumberField,
    NumberFieldVariant::Stepper,
    #[doc = "A number with minus and plus buttons on each side."]
    Stepper
);
alias!(
    NumberField,
    NumberFieldVariant::Currency,
    #[doc = "An amount with `unit` as its currency sign before it."]
    CurrencyInput
);
alias!(
    NumberField,
    NumberFieldVariant::Percent,
    #[doc = "A percentage, with a percent sign after it."]
    PercentInput
);
alias!(
    NumberField,
    NumberFieldVariant::Unit,
    #[doc = "A number with `unit` after it."]
    UnitInput
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_variant_places_its_sign() {
        let unit = SharedString::from("Hz");
        assert_eq!(signs(NumberFieldVariant::Unit, unit.clone()).1, unit);
        assert_eq!(signs(NumberFieldVariant::Currency, unit.clone()).0, unit);
        assert_eq!(signs(NumberFieldVariant::Percent, unit.clone()).1, "%");
        assert_eq!(signs(NumberFieldVariant::Default, unit), Default::default());
    }
}
