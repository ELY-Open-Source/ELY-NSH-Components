//! 2591 GraderConfig: how answers are graded: the grader kind, the rubric a judge follows, the score to pass, and a key to save it. (compose 56501100)

use ely_nsh_base::{ButtonVariant, NumberRange, RadioGroupVariant, StackVariant, button, radio_group, slider, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GraderConfig`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GraderConfigProps {
    /// The rubric.
    #[prop(default)]
    pub rubric: Prop<SharedString>,
    /// Exact match, contains, judge or code.
    #[prop(default)]
    pub kind: Prop<u32>,
    /// The score to pass, 0 to 1.
    #[prop(default)]
    pub pass: Prop<f64>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<GraderConfigVariant>,
}

/// The looks of [`GraderConfig`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GraderConfigVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`GraderConfig`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GraderConfigEvent {
    /// The grader was saved.
    #[args(kind, rubric, pass)]
    Save(u32, String, f64),
}

/// how answers are graded: the grader kind, the rubric a judge follows, the score to pass, and a key to save it.
#[component]
pub fn GraderConfig(props: GraderConfigProps, cx: Scope<GraderConfigEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kind = signal(props.kind.get_untracked());
            effect(move || kind.set(props.kind.get()));
            let rubric = signal(props.rubric.get_untracked().to_string());
            effect(move || rubric.set(props.rubric.get().to_string()));
            let pass = signal(props.pass.get_untracked());
            effect(move || pass.set(props.pass.get()));
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::GC_KIND()).items(split(copy::GC_KINDS())).hints(split(copy::GC_HINTS())).value(Prop::bind(move || kind.get())).on_change(move |i: &u32| kind.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { GraderConfigVariant::List => RadioGroupVariant::List, GraderConfigVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    text_area().label(copy::GC_RUBRIC()).placeholder(copy::GC_RUBRIC_HINT()).max(2000u32).disabled(Prop::bind(move || kind.get() != 2))
                        .value(Prop::bind(move || SharedString::from(rubric.get()))).on_change(move |v: &String| rubric.set(v.clone()))
                )
                .child(
                    slider().label(copy::GC_PASS()).value(Prop::bind(move || vec![pass.get()])).range(NumberRange::new(0.0, 1.0, 0.05)).format(copy::GC_FORMAT())
                        .on_change(move |v: &Vec<f64>| if let Some(&x) = v.first() { pass.set(x) })
                )
                .child(
                    button().label(copy::GC_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(GraderConfigEvent::Save(kind.get_untracked(), rubric.get_untracked(), pass.get_untracked())))
                )
        })
    })
}
