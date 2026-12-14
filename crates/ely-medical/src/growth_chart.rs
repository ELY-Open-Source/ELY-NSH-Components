//! 0869 GrowthChart: a child's growth against the reference curves: the 3rd, 50th and 97th percentile lines by age, the child's own measures over them, and where the latest falls. (compose 3d84b62d)

use ely_nsh_base::{LineChartVariant, StackVariant, line_chart, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GrowthChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GrowthChartProps {
    /// The ages along the bottom.
    #[prop(default)]
    pub ages: Prop<Vec<SharedString>>,
    /// The 3rd, 50th and 97th percentile values at each age.
    #[prop(default)]
    pub curves: Prop<Vec<Vec<f64>>>,
    /// The child's measures at each age.
    #[prop(default)]
    pub child: Prop<Vec<f64>>,
    /// The measure's unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Where the latest measure falls.
    #[prop(default)]
    pub percentile: Prop<f64>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<GrowthChartVariant>,
}

/// The looks of [`GrowthChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GrowthChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// a child's growth against the reference curves: the 3rd, 50th and 97th percentile lines by age, the child's own measures over them, and where the latest falls.
#[component]
pub fn GrowthChart(props: GrowthChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::GC_PERCENTILE()).value(props.percentile).unit(copy::GC_TH())
                )
                .child(
                    line_chart().label(copy::GC_CHART()).series(split(copy::GC_SERIES())).ticks(props.ages).unit(props.unit)
                        .values(Prop::bind(move || { let mut v = props.curves.get(); v.push(props.child.get()); v }))
                        .variant(Prop::bind(move || match props.variant.get() { GrowthChartVariant::Line => LineChartVariant::Line, GrowthChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
