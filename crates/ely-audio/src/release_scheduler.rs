//! 1385 ReleaseScheduler: planning a release: the release date, the stores to send it to, a countdown to the day, and a key to schedule it. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, CountdownVariant, DatePickerVariant, Size, StackVariant, button, checkbox_group, countdown, date_picker, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReleaseScheduler`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReleaseSchedulerProps {
    /// The release date, 2026-12-09.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// The stores.
    #[prop(default)]
    pub stores: Prop<Vec<SharedString>>,
    /// The stores chosen.
    #[prop(default)]
    pub chosen: Prop<Vec<SharedString>>,
    /// The release moment in ms since the Unix epoch.
    #[prop(default)]
    pub target: Prop<f64>,
    /// Segment or inline countdown.
    #[prop(default)]
    pub variant: Prop<ReleaseSchedulerVariant>,
}

/// The looks of [`ReleaseScheduler`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReleaseSchedulerVariant {
    /// Segments.
    #[default]
    Segments,
    /// One line.
    Inline,
}

/// What a [`ReleaseScheduler`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReleaseSchedulerEvent {
    /// The date changed.
    #[args(date)]
    Date(String),
    /// The stores chosen changed.
    #[args(stores)]
    Stores(Vec<String>),
    /// Schedule was pressed.
    Schedule,
}

/// planning a release: the release date, the stores to send it to, a countdown to the day, and a key to schedule it.
#[component]
pub fn ReleaseScheduler(props: ReleaseSchedulerProps, cx: Scope<ReleaseSchedulerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    date_picker().label(copy::RL_DATE()).value(props.date).keys(split(copy::RL_KEYS())).weekdays(split(copy::RL_WEEKDAYS())).months(split(copy::RL_MONTHS())).variant(DatePickerVariant::Single).size(Size::Small)
                        .on_change(move |v: &String| cx.emit(ReleaseSchedulerEvent::Date(v.clone())))
                )
                .child(
                    checkbox_group().label(copy::RL_STORES()).items(props.stores).value(props.chosen).variant(CheckboxGroupVariant::List).size(Size::Small)
                        .on_change(move |v: &Vec<String>| cx.emit(ReleaseSchedulerEvent::Stores(v.clone())))
                )
                .child(
                    countdown().label(copy::RL_COUNTDOWN()).target(props.target).units(split(copy::RL_UNITS())).done(copy::RL_OUT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ReleaseSchedulerVariant::Segments => CountdownVariant::Segments, ReleaseSchedulerVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    button().label(copy::RL_GO()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ReleaseSchedulerEvent::Schedule))
                )
        })
    })
}
