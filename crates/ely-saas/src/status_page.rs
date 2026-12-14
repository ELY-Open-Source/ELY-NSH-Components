//! 1150 StatusPage: the service's health in public: one line for the whole, each part with its status lamp, a grid of uptime per day, and the past incidents in order. (compose 3f0af7ff)

use ely_nsh_base::{CalloutVariant, HeatmapVariant, Size, StackVariant, StatusDotVariant, TimelineVariant, callout, heatmap, stack, status_dot, text, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StatusPage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StatusPageProps {
    /// The service's parts.
    #[prop(default)]
    pub parts: Prop<Vec<SharedString>>,
    /// Each part's state: 0 working, 1 degraded, 2 down, 3 maintenance.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// The days on the uptime grid.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Each part's uptime per day, 0 to 100.
    #[prop(default)]
    pub uptime: Prop<Vec<Vec<f64>>>,
    /// The past incidents, newest first.
    #[prop(default)]
    pub incidents: Prop<Vec<SharedString>>,
    /// When each began.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Uptime as cells or dots.
    #[prop(default)]
    pub variant: Prop<StatusPageVariant>,
}

/// The looks of [`StatusPage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StatusPageVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`StatusPage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StatusPageEvent {
    /// An incident was opened.
    #[args(incident)]
    Incident(u32),
}

/// the service's health in public: one line for the whole, each part with its status lamp, a grid of uptime per day, and the past incidents in order.
#[component]
pub fn StatusPage(props: StatusPageProps, cx: Scope<StatusPageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let worst = move || props.states.with(|s| s.iter().copied().max().unwrap_or(0));
            let parts = dynamic(move || stack().variant(StackVariant::Column).children(props.parts.get().into_iter().enumerate().map(|(i, p)| { let s = props.states.with(|v| v.get(i).copied().unwrap_or(0));
                stack().variant(StackVariant::Row).child(status_dot().label(SharedString::from(ely_nsh_base::copy::parts(copy::SP_STATES()).into_iter().nth(s as usize).unwrap_or_default())).size(Size::Small)
                    .variant(match s { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline })).child(text().text(p)) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::SP_OVERALL()).into_iter().nth(worst().min(2) as usize).unwrap_or_default()))).body(copy::SP_BODY())
                        .variant(Prop::bind(move || if worst() == 0 { CalloutVariant::Note } else { CalloutVariant::Warning }))
                )
                .child(
                    parts
                )
                .child(
                    heatmap().label(copy::SP_UPTIME()).rows(props.parts).columns(props.days).values(props.uptime).legend(split(copy::SP_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { StatusPageVariant::Cells => HeatmapVariant::Cells, StatusPageVariant::Dots => HeatmapVariant::Dots }))
                )
                .child(
                    timeline().label(copy::SP_HISTORY()).events(props.incidents).times(props.times).now(copy::SP_NOW()).current(u32::MAX).variant(TimelineVariant::Ledger)
                        .on_select(move |i: &u32| cx.emit(StatusPageEvent::Incident(*i)))
                )
        })
    })
}
