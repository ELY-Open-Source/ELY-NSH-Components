//! 2018 ScheduledPublish: setting when a video goes live: the date and time, the time zone in use, the count to that moment, and a schedule key. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CaptionVariant, CountdownVariant, DatePickerVariant, Size, StackVariant, button, caption, countdown, date_picker, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScheduledPublish`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScheduledPublishProps {
    /// The date and time, `2026-12-09T09:30`.
    #[prop(default)]
    pub when: Prop<SharedString>,
    /// The time zone in use.
    #[prop(default)]
    pub zone: Prop<SharedString>,
    /// The moment, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub target: Prop<f64>,
    /// Segments or inline.
    #[prop(default)]
    pub variant: Prop<ScheduledPublishVariant>,
}

/// The looks of [`ScheduledPublish`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScheduledPublishVariant {
    /// Segments.
    #[default]
    Segments,
    /// Inline.
    Inline,
}

/// What a [`ScheduledPublish`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScheduledPublishEvent {
    /// The video was scheduled.
    #[args(when)]
    Schedule(String),
    /// The moment changed.
    #[args(when)]
    Change(String),
}

/// setting when a video goes live: the date and time, the time zone in use, the count to that moment, and a schedule key.
#[component]
pub fn ScheduledPublish(props: ScheduledPublishProps, cx: Scope<ScheduledPublishEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.when.get_untracked());
            effect(move || at.set(props.when.get()));
            stack().variant(StackVariant::Column)
                .child(
                    date_picker().label(copy::SD_WHEN()).value(Prop::bind(move || at.get())).keys(split(copy::SD_KEYS())).weekdays(split(copy::SD_WEEKDAYS())).months(split(copy::SD_MONTHS())).variant(DatePickerVariant::Time)
                        .on_change(move |v: &String| { at.set(v.clone().into()); cx.emit(ScheduledPublishEvent::Change(v.clone())) })
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::SD_ZONE().replace("{zone}", &props.zone.get()))))
                )
                .child(
                    countdown().label(copy::SD_IN()).target(props.target).units(split(copy::SD_UNITS())).done(copy::SD_LIVE()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ScheduledPublishVariant::Segments => CountdownVariant::Segments, ScheduledPublishVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    button().label(copy::SD_SCHEDULE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ScheduledPublishEvent::Schedule(at.get_untracked().to_string())))
                )
        })
    })
}
