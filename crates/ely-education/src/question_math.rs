//! 0977 QuestionMath: a worked maths answer: the problem, a formula field with the usual functions, the value it works out to, and a key that checks it against the answer within a tolerance. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, FormulaInputVariant, HeadingVariant, LedIndicatorVariant, NumberDisplayVariant, Size, StackVariant, button, formula_input, heading, led_indicator, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuestionMath`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestionMathProps {
    /// Where it sits.
    #[prop(default)]
    pub progress: Prop<SharedString>,
    /// The problem.
    #[prop(default)]
    pub problem: Prop<SharedString>,
    /// The right value.
    #[prop(default)]
    pub answer: Prop<f64>,
    /// The answer's unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Field or inline formula.
    #[prop(default)]
    pub variant: Prop<QuestionMathVariant>,
}

/// The looks of [`QuestionMath`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuestionMathVariant {
    /// A field.
    #[default]
    Field,
    /// Inline.
    Inline,
}

/// What a [`QuestionMath`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionMathEvent {
    /// A formula was checked.
    #[args(formula, right)]
    Answer(String, bool),
}

/// a worked maths answer: the problem, a formula field with the usual functions, the value it works out to, and a key that checks it against the answer within a tolerance.
#[component]
pub fn QuestionMath(props: QuestionMathProps, cx: Scope<QuestionMathEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let formula = signal(String::new());
            let value = signal(None::<f64>);
            let checked = signal(false);
            let right = move || value.get().is_some_and(|v| (v - props.answer.get()).abs() <= props.answer.get().abs() * 0.001 + 1e-9);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.problem).index(props.progress).variant(HeadingVariant::Section)
                )
                .child(
                    formula_input().label(copy::QX_FORMULA()).placeholder(copy::QX_HINT()).functions(split(copy::QX_FUNCTIONS())).descriptions(split(copy::QX_FUNCTION_NOTES())).labels(split(copy::QX_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { QuestionMathVariant::Field => FormulaInputVariant::Field, QuestionMathVariant::Inline => FormulaInputVariant::Inline }))
                        .on_change(move |s: &String| { formula.set(s.clone()); checked.set(false) })
                        .on_submit(move |v: &f64| value.set(Some(*v)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::QX_VALUE()).value(Prop::bind(move || value.get().unwrap_or(0.0))).decimals(3).unit(props.unit).variant(NumberDisplayVariant::Plain).size(Size::Small)
                        )
                        .child(
                            button().label(copy::QX_CHECK()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || value.get().is_none()))
                                .on_press(move || { checked.set(true); cx.emit(QuestionMathEvent::Answer(formula.get(), right())) })
                        )
                        .child(
                            led_indicator().label(copy::QX_RESULT()).lit(Prop::bind(move || checked.get() && right())).on(copy::QX_RIGHT()).off(Prop::bind(move || SharedString::from(if checked.get() { copy::QX_WRONG() } else { copy::QX_WAITING() }))).variant(LedIndicatorVariant::Signal)
                        )
                )
        })
    })
}
