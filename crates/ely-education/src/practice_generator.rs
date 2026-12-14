//! 0987 PracticeGenerator: making a practice set: the topic from a menu, the difficulty, how many questions, which kinds of question, and a key that builds the set. (compose 0ca0a536)

use ely_nsh_base::{CheckboxGroupVariant, FormVariant, NumberFieldVariant, NumberRange, SelectItem, SelectVariant, checkbox_group, form, number_field, segmented_control, select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PracticeGenerator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PracticeGeneratorProps {
    /// The topics to pick from.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<PracticeGeneratorVariant>,
}

/// The looks of [`PracticeGenerator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PracticeGeneratorVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`PracticeGenerator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PracticeGeneratorEvent {
    /// A practice set was asked for.
    #[args(topic, level, count, kinds)]
    Generate(u32, u32, u32, Vec<String>),
}

/// making a practice set: the topic from a menu, the difficulty, how many questions, which kinds of question, and a key that builds the set.
#[component]
pub fn PracticeGenerator(props: PracticeGeneratorProps, cx: Scope<PracticeGeneratorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let topic = signal(None::<u32>);
            let level = signal(1u32);
            let count = signal(10.0f64);
            let kinds = signal(Vec::<String>::new());
            let missing = signal(false);
            form().title(copy::PG_TITLE()).submit(copy::PG_BUILD()).reset(copy::PG_RESET()).message(Prop::bind(move || SharedString::from(if missing.get() { copy::PG_MISSING() } else { SharedString::default() }))).invalid(Prop::bind(move || missing.get()))
                .variant(Prop::bind(move || match props.variant.get() { PracticeGeneratorVariant::Sheet => FormVariant::Sheet, PracticeGeneratorVariant::Bare => FormVariant::Bare }))
                .on_submit(move || { match topic.get() { Some(t) if kinds.with(|k| !k.is_empty()) => { missing.set(false); cx.emit(PracticeGeneratorEvent::Generate(t, level.get(), count.get() as u32, kinds.get())) } _ => missing.set(true) } })
                .on_reset(move || { topic.set(None); level.set(1); count.set(10.0); kinds.set(Vec::new()); missing.set(false) })
                .child(
                    select().label(copy::PG_TOPIC()).items(Prop::bind(move || props.topics.get().into_iter().enumerate().map(|(i, t)| SelectItem::new(i.to_string(), t)).collect::<Vec<_>>())).placeholder(copy::PG_PICK()).clear(copy::PG_CLEAR()).variant(SelectVariant::Outline)
                        .on_change(move |v: &String| topic.set(v.parse().ok()))
                )
                .child(
                    segmented_control().label(copy::PG_LEVEL()).items(split(copy::PG_LEVELS())).value(Prop::bind(move || level.get())).on_change(move |i: &u32| level.set(*i))
                )
                .child(
                    number_field().label(copy::PG_COUNT()).value(Prop::bind(move || count.get())).range(NumberRange::new(5.0, 50.0, 5.0)).variant(NumberFieldVariant::Stepper).on_change(move |v: &f64| count.set(*v))
                )
                .child(
                    checkbox_group().label(copy::PG_KINDS()).items(split(copy::PG_KIND_NAMES())).variant(CheckboxGroupVariant::List).on_change(move |v: &Vec<String>| kinds.set(v.clone()))
                )
        })
    })
}
