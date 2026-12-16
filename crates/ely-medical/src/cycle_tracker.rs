//! 0922 CycleTracker: a menstrual cycle: the day of the cycle in cells, the phase it falls in from period to luteal, today's symptoms picked as chips, and a key to log them. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, CounterVariant, PanelVariant, StepIndicatorVariant, button, chip_select, counter, panel, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CycleTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CycleTrackerProps {
    /// The day of the cycle, from 1.
    #[prop(default)]
    pub day: Prop<u32>,
    /// The usual cycle length, days.
    #[prop(default)]
    pub cycle: Prop<u32>,
    /// The usual period length, days.
    #[prop(default)]
    pub period: Prop<u32>,
    /// The symptoms to pick from.
    #[prop(default)]
    pub symptoms: Prop<Vec<SharedString>>,
    /// Stops or numbered phases.
    #[prop(default)]
    pub variant: Prop<CycleTrackerVariant>,
}

/// The looks of [`CycleTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CycleTrackerVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered.
    Numbered,
}

/// What a [`CycleTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CycleTrackerEvent {
    /// Today's symptoms were logged.
    #[args(symptoms)]
    Log(Vec<String>),
}

/// a menstrual cycle: the day of the cycle in cells, the phase it falls in from period to luteal, today's symptoms picked as chips, and a key to log them.
#[component]
pub fn CycleTracker(props: CycleTrackerProps, cx: Scope<CycleTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(Vec::<String>::new());
            let phase = move || { let (d, c) = (props.day.get(), props.cycle.get()); if d <= props.period.get() { 0 } else if d + 16 < c { 1 } else if d + 12 <= c { 2 } else { 3 } };
            panel().title(copy::CY_TITLE()).meta(Prop::bind(move || SharedString::from(copy::CY_LENGTH().replace("{n}", &props.cycle.get().to_string())))).variant(PanelVariant::Ruled)
                .child(
                    counter().label(copy::CY_DAY()).value(props.day).places(2).variant(CounterVariant::Ink)
                )
                .child(
                    step_indicator().items(split(copy::CY_PHASES())).value(Prop::bind(phase)).step_label(copy::CY_STEP()).complete(copy::CY_DONE()).current(copy::CY_NOW()).upcoming(copy::CY_NEXT())
                        .variant(Prop::bind(move || match props.variant.get() { CycleTrackerVariant::Stops => StepIndicatorVariant::Stops, CycleTrackerVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    chip_select().label(copy::CY_SYMPTOMS()).items(props.symptoms).value(Prop::bind(move || picked.with(|p| p.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| picked.set(v.clone())).variant(ChipSelectVariant::Accent)
                )
                .child(
                    button().label(copy::CY_LOG()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CycleTrackerEvent::Log(picked.get())))
                )
        })
    })
}
