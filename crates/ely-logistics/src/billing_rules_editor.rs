//! 0812 BillingRulesEditor: the rules that price a customer's logistics: each rule listed with its charge, a new one built from conditions with a rate, added with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, ListVariant, NumberFieldVariant, NumberRange, StackVariant, button, list, number_field, query_builder, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BillingRulesEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BillingRulesEditorProps {
    /// The rules in force.
    #[prop(default)]
    pub rules: Prop<Vec<SharedString>>,
    /// Each rule's charge.
    #[prop(default)]
    pub charges: Prop<Vec<SharedString>>,
    /// What a condition can test.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// Rule rows or an index.
    #[prop(default)]
    pub variant: Prop<BillingRulesEditorVariant>,
}

/// The looks of [`BillingRulesEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BillingRulesEditorVariant {
    /// Rule rows.
    #[default]
    Rows,
    /// A numbered index.
    Index,
}

/// What a [`BillingRulesEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BillingRulesEditorEvent {
    /// A rule was added.
    #[args(condition, rate)]
    Add(String, f64),
}

/// the rules that price a customer's logistics: each rule listed with its charge, a new one built from conditions with a rate, added with a key.
#[component]
pub fn BillingRulesEditor(props: BillingRulesEditorProps, cx: Scope<BillingRulesEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let rate = signal(0.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::BR_RULES()).items(props.rules).descriptions(props.charges).empty(copy::BR_NONE())
                        .variant(Prop::bind(move || match props.variant.get() { BillingRulesEditorVariant::Rows => ListVariant::Rows, BillingRulesEditorVariant::Index => ListVariant::Index }))
                )
                .child(
                    query_builder().title(copy::BR_NEW()).fields(props.fields).operators(split(copy::BR_OPERATORS())).placeholder(copy::BR_VALUE()).combinators(split(copy::BR_JOINS())).add(copy::BR_ADD_CONDITION()).remove(copy::BR_REMOVE()).preview(copy::BR_PREVIEW())
                        .on_change(move |q: &String| query.set(q.clone()))
                )
                .child(
                    number_field().label(copy::BR_RATE()).value(Prop::bind(move || rate.get())).range(NumberRange::new(0.0, 99999.0, 0.01)).variant(NumberFieldVariant::Currency).on_change(move |x: &f64| rate.set(*x))
                )
                .child(
                    button().label(copy::BR_ADD()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || query.with(|q| q.trim().is_empty())))
                        .on_press(move || cx.emit(BillingRulesEditorEvent::Add(query.get(), rate.get())))
                )
        })
    })
}
