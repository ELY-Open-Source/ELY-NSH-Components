//! 2196 LineOverview: a production line at a glance: its name and shift, the line's output, OEE and rate, and each station with its state to open. (compose 247baaca)

use ely_nsh_base::{HeadingVariant, KpiStripVariant, ListVariant, StackVariant, heading, kpi_strip, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LineOverview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LineOverviewProps {
    /// The line.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The shift.
    #[prop(default)]
    pub shift: Prop<SharedString>,
    /// Output, OEE and rate, with units.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Each station.
    #[prop(default)]
    pub stations: Prop<Vec<SharedString>>,
    /// Each station's state.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<LineOverviewVariant>,
}

/// The looks of [`LineOverview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LineOverviewVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`LineOverview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LineOverviewEvent {
    /// A station was opened.
    #[args(station)]
    Open(u32),
}

/// a production line at a glance: its name and shift, the line's output, OEE and rate, and each station with its state to open.
#[component]
pub fn LineOverview(props: LineOverviewProps, cx: Scope<LineOverviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.name).index(props.shift).variant(HeadingVariant::Title)
                )
                .child(
                    kpi_strip().label(copy::LO_FIGURES()).items(split(copy::LO_TERMS())).values(props.figures).variant(KpiStripVariant::Ink)
                )
                .child(
                    list().label(copy::LO_STATIONS()).items(props.stations).descriptions(props.states).empty(copy::LO_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { LineOverviewVariant::Rows => ListVariant::Rows, LineOverviewVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(LineOverviewEvent::Open(*i)))
                )
        })
    })
}
