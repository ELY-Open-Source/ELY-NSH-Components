//! 2035 TipJar: tipping a creator: set amounts or one typed in, a note to send with it, and a send key naming the sum. (compose 91068e5b)

use ely_nsh_base::{ButtonGroupVariant, ButtonVariant, HeadingVariant, NumberFieldVariant, NumberRange, Size, StackVariant, button, button_group, heading, number_field, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TipJar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TipJarProps {
    /// The set amounts.
    #[prop(default)]
    pub amounts: Prop<Vec<SharedString>>,
    /// The currency mark.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Who is tipped.
    #[prop(default)]
    pub creator: Prop<SharedString>,
    /// Outline or primary amounts.
    #[prop(default)]
    pub variant: Prop<TipJarVariant>,
}

/// The looks of [`TipJar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TipJarVariant {
    /// Outline amounts.
    #[default]
    Outline,
    /// Primary amounts.
    Primary,
}

/// What a [`TipJar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TipJarEvent {
    /// A tip was sent.
    #[args(amount, note)]
    Tip(f64, String),
}

/// tipping a creator: set amounts or one typed in, a note to send with it, and a send key naming the sum.
#[component]
pub fn TipJar(props: TipJarProps, cx: Scope<TipJarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let sum = signal(0.0f64);
            let note = signal(SharedString::default());
            stack().variant(StackVariant::Column)
                .child(
                    heading().variant(HeadingVariant::Section).text(Prop::bind(move || SharedString::from(copy::TJ_TITLE().replace("{name}", &props.creator.get()))))
                )
                .child(
                    button_group().label(copy::TJ_AMOUNTS()).items(props.amounts).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TipJarVariant::Outline => ButtonGroupVariant::Outline, TipJarVariant::Primary => ButtonGroupVariant::Primary }))
                        .on_press(move |i: &u32| sum.set(props.amounts.with(|a| a.get(*i as usize).and_then(|v| v.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().ok()).unwrap_or(0.0))))
                )
                .child(
                    number_field().label(copy::TJ_OTHER()).value(Prop::bind(move || sum.get())).range(NumberRange::new(0.0, 500.0, 1.0)).units(Prop::bind(move || vec![props.currency.get()])).variant(NumberFieldVariant::Currency).size(Size::Small)
                        .on_change(move |v: &f64| sum.set(*v))
                )
                .child(
                    text_field().label(copy::TJ_NOTE()).placeholder(copy::TJ_NOTE_HINT()).value(Prop::bind(move || note.get())).size(Size::Small)
                        .on_change(move |v: &String| note.set(v.clone().into()))
                )
                .child(
                    button().variant(ButtonVariant::Accent).disabled(Prop::bind(move || sum.get() <= 0.0))
                        .label(Prop::bind(move || SharedString::from(copy::TJ_SEND().replace("{amount}", &format!("{}{:.0}", props.currency.get(), sum.get())))))
                        .on_press(move || cx.emit(TipJarEvent::Tip(sum.get_untracked(), note.get_untracked().to_string())))
                )
        })
    })
}
