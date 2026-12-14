//! 1738 InRideMap: the ride under way: the route drawn as a trace of distance left, the time and distance to go, and the next turn. (compose f117ead0)

use ely_nsh_base::{CalloutVariant, KpiStripVariant, LineChartVariant, StackVariant, callout, kpi_strip, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InRideMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InRideMapProps {
    /// Distance left at each minute so far, in km.
    #[prop(default)]
    pub left: Prop<Vec<f64>>,
    /// Time left, distance left and arrival, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// The next turn.
    #[prop(default)]
    pub turn: Prop<SharedString>,
    /// A line or an area.
    #[prop(default)]
    pub variant: Prop<InRideMapVariant>,
}

/// The looks of [`InRideMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InRideMapVariant {
    /// A line.
    #[default]
    Line,
    /// A filled area.
    Area,
}

/// the ride under way: the route drawn as a trace of distance left, the time and distance to go, and the next turn.
#[component]
pub fn InRideMap(props: InRideMapProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    line_chart().label(copy::IR_ROUTE()).series(split(copy::IR_SERIES())).values(Prop::bind(move || vec![props.left.get()])).unit(copy::IR_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { InRideMapVariant::Line => LineChartVariant::Line, InRideMapVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    kpi_strip().label(copy::IR_FIGURES()).items(split(copy::IR_ITEMS())).values(props.figures).variant(KpiStripVariant::Ink)
                )
                .child(
                    callout().title(copy::IR_NEXT()).body(props.turn).variant(CalloutVariant::Note)
                )
        })
    })
}
