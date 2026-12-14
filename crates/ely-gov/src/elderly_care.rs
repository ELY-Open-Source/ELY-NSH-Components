//! 2516 ElderlyCare: asking for elderly care: the service, a day on the calendar, the hotline, and a request key. (compose 13cd6e1b)

use ely_nsh_base::{ButtonVariant, RadioGroupVariant, Size, StackVariant, button, calendar, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ElderlyCare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ElderlyCareProps {
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// A line on each service.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// Each service's cost.
    #[prop(default)]
    pub costs: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<ElderlyCareVariant>,
}

/// The looks of [`ElderlyCare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ElderlyCareVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`ElderlyCare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ElderlyCareEvent {
    /// A service was requested.
    #[args(service, day)]
    Request(u32, String),
    /// The hotline was pressed.
    Call,
}

/// asking for elderly care: the service, a day on the calendar, the hotline, and a request key.
#[component]
pub fn ElderlyCare(props: ElderlyCareProps, cx: Scope<ElderlyCareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let service = signal(0u32);
            let day = signal(SharedString::default());
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::EL_SERVICES()).items(props.services).hints(props.hints).meta(props.costs).value(Prop::bind(move || service.get())).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { ElderlyCareVariant::List => RadioGroupVariant::List, ElderlyCareVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| service.set(*i))
                )
                .child(
                    calendar().label(copy::EL_DAY()).value(Prop::bind(move || day.get())).controls(split(copy::EL_MONTH_KEYS())).weekdays(split(copy::EL_WEEKDAYS())).months(split(copy::EL_MONTHS()))
                        .on_change(move |v: &String| day.set(SharedString::from(v.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::EL_REQUEST()).variant(ButtonVariant::Primary).size(Size::Large).disabled(Prop::bind(move || day.get().is_empty()))
                                .on_press(move || cx.emit(ElderlyCareEvent::Request(service.get(), day.get().to_string())))
                        )
                        .child(
                            button().label(copy::EL_CALL()).variant(ButtonVariant::Outline).size(Size::Large).on_press(move || cx.emit(ElderlyCareEvent::Call))
                        )
                )
        })
    })
}
