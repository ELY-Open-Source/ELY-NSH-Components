//! 0690 PriceRuleEditor: a price rule: which products it hits as a built query, the cut in percent, the dates it runs and a switch to turn it on; saved with a key. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, DatePickerVariant, NumberFieldVariant, NumberRange, PanelVariant, button, date_picker, number_field, panel, query_builder, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PriceRuleEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PriceRuleEditorProps {
    /// What a rule can test.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The cut, in percent.
    #[prop(default)]
    pub percent: Prop<f64>,
    /// A single date or a range.
    #[prop(default)]
    pub variant: Prop<PriceRuleEditorVariant>,
}

/// The looks of [`PriceRuleEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PriceRuleEditorVariant {
    /// Runs between two dates.
    #[default]
    Range,
    /// Runs from a date.
    Single,
}

/// What a [`PriceRuleEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PriceRuleEditorEvent {
    /// The rule was saved.
    #[args(query, percent, on)]
    Save(String, f64, bool),
}

/// a price rule: which products it hits as a built query, the cut in percent, the dates it runs and a switch to turn it on; saved with a key.
#[component]
pub fn PriceRuleEditor(props: PriceRuleEditorProps, cx: Scope<PriceRuleEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let cut = signal(0.0f64);
            effect(move || cut.set(props.percent.get()));
            let on = signal(true);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::RU_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    query_builder().title(copy::RU_WHEN()).fields(props.fields).operators(split(copy::RU_OPERATORS())).placeholder(copy::RU_VALUE()).combinators(split(copy::RU_JOINS()))
                        .add(copy::RU_ADD()).remove(copy::RU_REMOVE()).preview(copy::RU_PREVIEW()).on_change(move |q: &String| query.set(q.clone()))
                )
                .child(
                    number_field().label(copy::RU_CUT()).value(Prop::bind(move || cut.get())).range(NumberRange::new(0.0, 90.0, 1.0)).variant(NumberFieldVariant::Percent).on_change(move |x: &f64| cut.set(*x))
                )
                .child(
                    date_picker().label(copy::RU_DATES()).keys(split(copy::RU_KEYS())).weekdays(split(copy::RU_WEEKDAYS())).months(split(copy::RU_MONTHS()))
                        .variant(Prop::bind(move || match props.variant.get() { PriceRuleEditorVariant::Range => DatePickerVariant::Range, PriceRuleEditorVariant::Single => DatePickerVariant::Single }))
                )
                .child(
                    switch().label(copy::RU_ACTIVE()).on(copy::RU_ON()).off(copy::RU_OFF()).checked(Prop::bind(move || on.get())).on_change(move |v: &bool| on.set(*v))
                )
                .child(
                    button().label(copy::RU_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PriceRuleEditorEvent::Save(query.get(), cut.get(), on.get())))
                )
        })
    })
}
