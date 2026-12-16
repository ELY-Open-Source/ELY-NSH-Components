//! 1012 CourseRegistration: picking next term's courses: the sections to tick with their times and seats left, the credits picked against the cap on a lamp bar, a warning when times clash, and a key to register. (compose 06b0671c)

use ely_nsh_base::{AlertVariant, ButtonVariant, CheckboxGroupVariant, LedBarVariant, StackVariant, alert, button, checkbox_group, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CourseRegistration`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CourseRegistrationProps {
    /// The course sections.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// Each section's meeting times and seats left.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each section's credits.
    #[prop(default)]
    pub credits: Prop<Vec<f64>>,
    /// Each section's time slot; the same slot clashes.
    #[prop(default)]
    pub slots: Prop<Vec<u32>>,
    /// The most credits allowed.
    #[prop(default)]
    pub cap: Prop<f64>,
    /// List or cards.
    #[prop(default)]
    pub variant: Prop<CourseRegistrationVariant>,
}

/// The looks of [`CourseRegistration`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CourseRegistrationVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`CourseRegistration`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CourseRegistrationEvent {
    /// Registering for these was asked for.
    #[args(sections)]
    Register(Vec<u32>),
}

/// picking next term's courses: the sections to tick with their times and seats left, the credits picked against the cap on a lamp bar, a warning when times clash, and a key to register.
#[component]
pub fn CourseRegistration(props: CourseRegistrationProps, cx: Scope<CourseRegistrationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(Vec::<String>::new());
            let chosen = move || props.sections.with(|s| ticked.with(|t| (0..s.len() as u32).filter(|i| t.iter().any(|x| x.as_str() == s[*i as usize].as_ref())).collect::<Vec<_>>()));
            let total = move || { let c = chosen(); props.credits.with(|cr| c.iter().filter_map(|i| cr.get(*i as usize)).sum::<f64>()) };
            let clash = move || { let c = chosen(); props.slots.with(|s| c.iter().enumerate().any(|(k, i)| c[k + 1..].iter().any(|j| s.get(*i as usize) == s.get(*j as usize)))) };
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::CR_LABEL()).items(props.sections).hints(props.times)
                        .variant(Prop::bind(move || match props.variant.get() { CourseRegistrationVariant::List => CheckboxGroupVariant::List, CourseRegistrationVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| ticked.set(v.clone()))
                )
                .child(
                    led_bar().label(copy::CR_CREDITS()).value(Prop::bind(move || (total() / props.cap.get().max(1.0)).min(1.0) as f32))
                        .readout(Prop::bind(move || SharedString::from(copy::CR_READOUT().replace("{n}", &format!("{:.0}", total())).replace("{cap}", &format!("{:.0}", props.cap.get())))))
                        .segments(10).variant(LedBarVariant::Dot)
                )
                .child(
                    alert().title(Prop::bind(move || SharedString::from(if clash() { copy::CR_CLASH() } else if total() > props.cap.get() { copy::CR_OVER() } else { SharedString::default() }))).body(Prop::bind(move || SharedString::from(if clash() { copy::CR_CLASH_BODY() } else if total() > props.cap.get() { copy::CR_OVER_BODY() } else { SharedString::default() }))).variant(AlertVariant::Warning)
                )
                .child(
                    button().label(copy::CR_REGISTER()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || chosen().is_empty() || clash() || total() > props.cap.get()))
                        .on_press(move || cx.emit(CourseRegistrationEvent::Register(chosen())))
                )
        })
    })
}
