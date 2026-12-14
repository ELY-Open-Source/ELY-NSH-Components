//! 0681 DailyCheckIn: a week of check-ins as seven lamps with each day's points, the streak counted, and a check-in key for today that latches once used. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CounterVariant, LedIndicatorVariant, PanelVariant, Size, StackVariant, TextVariant, button, counter, led_indicator, panel, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DailyCheckIn`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DailyCheckInProps {
    /// Days checked in this week before today.
    #[prop(default)]
    pub streak: Prop<u32>,
    /// The points each of the seven days gives.
    #[prop(default)]
    pub points: Prop<Vec<u32>>,
    /// Accent or signal lamps.
    #[prop(default)]
    pub variant: Prop<DailyCheckInVariant>,
}

/// The looks of [`DailyCheckIn`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DailyCheckInVariant {
    /// Accent lamps.
    #[default]
    Accent,
    /// Signal lamps.
    Signal,
}

/// What a [`DailyCheckIn`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DailyCheckInEvent {
    /// Today was checked in.
    CheckIn,
}

/// a week of check-ins as seven lamps with each day's points, the streak counted, and a check-in key for today that latches once used.
#[component]
pub fn DailyCheckIn(props: DailyCheckInProps, cx: Scope<DailyCheckInEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let done = signal(0u32);
            effect(move || done.set(props.streak.get()));
            let checked = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let week = dynamic(move || stack().variant(StackVariant::Grid).columns(7).children(split(copy::DC_DAYS()).into_iter().enumerate().map(|(i, day)|
                stack().variant(StackVariant::Column)
                    .child(led_indicator().label(day).lit((i as u32) < done.get()).on(copy::DC_IN()).off(copy::DC_OUT()).size(Size::Small)
                        .variant(match props.variant.get() { DailyCheckInVariant::Accent => LedIndicatorVariant::Accent, DailyCheckInVariant::Signal => LedIndicatorVariant::Signal }))
                    .child(text().variant(TextVariant::Muted).text(SharedString::from(copy::DC_POINTS().replace("{n}", &props.points.with(|p| p.get(i).copied().unwrap_or_default()).to_string()))))
            )).into_element());
            panel().title(copy::DC_TITLE()).variant(PanelVariant::Ruled)
                .child(week)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            counter().label(copy::DC_STREAK()).value(Prop::bind(move || done.get())).places(2).variant(CounterVariant::Ink).size(Size::Small)
                        )
                        .child(
                            button().variant(ButtonVariant::Primary).disabled(Prop::bind(move || checked.get()))
                                .label(Prop::bind(move || SharedString::from(if checked.get() { copy::DC_DONE() } else { copy::DC_CHECK() })))
                                .on_press(move || { checked.set(true); done.set(done.get() + 1); cx.emit(DailyCheckInEvent::CheckIn) })
                        )
                )
        })
    })
}
