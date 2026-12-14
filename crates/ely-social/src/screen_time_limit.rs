//! 1948 ScreenTimeLimit: time spent in the app: the last week's minutes as bars, today's share of the limit on a ring, the daily limit, and a reminder switch. (compose 514165b9)

use ely_nsh_base::{BarChartVariant, NumberFieldVariant, NumberRange, ProgressRingVariant, StackVariant, SwitchVariant, bar_chart, number_field, progress_ring, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScreenTimeLimit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScreenTimeLimitProps {
    /// Minutes used each day, Monday first.
    #[prop(default)]
    pub minutes: Prop<Vec<f64>>,
    /// Minutes used today.
    #[prop(default)]
    pub today: Prop<f64>,
    /// The daily limit in minutes.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// Ticked or segmented ring.
    #[prop(default)]
    pub variant: Prop<ScreenTimeLimitVariant>,
}

/// The looks of [`ScreenTimeLimit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScreenTimeLimitVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`ScreenTimeLimit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScreenTimeLimitEvent {
    /// The daily limit changed.
    #[args(minutes)]
    Limit(f64),
    /// Reminders were turned on or off.
    #[args(on)]
    Remind(bool),
}

/// time spent in the app: the last week's minutes as bars, today's share of the limit on a ring, the daily limit, and a reminder switch.
#[component]
pub fn ScreenTimeLimit(props: ScreenTimeLimitProps, cx: Scope<ScreenTimeLimitEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let limit = signal(props.limit.get_untracked());
            effect(move || limit.set(props.limit.get()));
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::TL_WEEK()).series(split(copy::TL_SERIES())).categories(split(copy::TL_DAYS())).unit(copy::TL_UNIT()).variant(BarChartVariant::Grouped)
                        .values(Prop::bind(move || vec![props.minutes.get()]))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::TL_TODAY()).format(copy::TL_SHARE())
                                .value(Prop::bind(move || (props.today.get() / limit.get().max(1.0)).clamp(0.0, 1.0)))
                                .variant(Prop::bind(move || match props.variant.get() { ScreenTimeLimitVariant::Ticks => ProgressRingVariant::Ticks, ScreenTimeLimitVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            number_field().label(copy::TL_LIMIT()).value(limit).range(NumberRange::new(15.0, 600.0, 15.0)).units(split(copy::TL_UNITS())).variant(NumberFieldVariant::Stepper)
                                .on_change(move |v: &f64| { limit.set(*v); cx.emit(ScreenTimeLimitEvent::Limit(*v)) })
                        )
                )
                .child(
                    switch().label(copy::TL_REMIND()).hint(copy::TL_REMIND_HINT()).on(copy::TL_ON()).off(copy::TL_OFF()).checked(true).variant(SwitchVariant::Fill)
                        .on_change(move |v: &bool| cx.emit(ScreenTimeLimitEvent::Remind(*v)))
                )
        })
    })
}
