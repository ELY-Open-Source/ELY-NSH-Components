//! 0406 DividendSchedule: upcoming dividends on a timeline by pay date, the next one counted down and the year's income totalled. (compose b5d59089)

use ely_nsh_base::{CountdownVariant, PanelVariant, Size, TimelineVariant, countdown, panel, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DividendSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DividendScheduleProps {
    /// Payer and amount per payment, as the caller writes them.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// Pay date per payment.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Ex-date and per-share amount per payment.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The next pay date, in Unix milliseconds.
    #[prop(default)]
    pub next: Prop<f64>,
    /// Income this year.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// Rail or ledger timeline.
    #[prop(default)]
    pub variant: Prop<DividendScheduleVariant>,
}

/// The looks of [`DividendSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DividendScheduleVariant {
    /// A rail timeline.
    #[default]
    Rail,
    /// A ledger timeline.
    Ledger,
}

/// What a [`DividendSchedule`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DividendScheduleEvent {
    /// A payment was opened.
    #[args(index)]
    Select(u32),
}

/// upcoming dividends on a timeline by pay date, the next one counted down and the year's income totalled.
#[component]
pub fn DividendSchedule(props: DividendScheduleProps, cx: Scope<DividendScheduleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let units = ely_nsh_base::copy::parts(copy::DS_UNITS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            panel().title(copy::DS_TITLE()).meta(props.total).variant(PanelVariant::Ruled)
                .child(
                    countdown().label(copy::DS_NEXT()).target(props.next).units(units).done(copy::DS_PAID()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    timeline().label(copy::DS_TITLE()).events(props.events).times(props.dates).details(props.details).now(copy::DS_TODAY())
                        .variant(Prop::bind(move || match props.variant.get() { DividendScheduleVariant::Rail => TimelineVariant::Rail, DividendScheduleVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(DividendScheduleEvent::Select(*i)))
                )
        })
    })
}
