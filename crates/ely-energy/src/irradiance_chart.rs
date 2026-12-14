//! 2321 IrradianceChart: sunlight on the site: the irradiance now on a dial, and global and plane-of-array irradiance through the day. (compose df1b3680)

use ely_nsh_base::{GaugeChartVariant, LineChartVariant, StackVariant, gauge_chart, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IrradianceChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IrradianceChartProps {
    /// Plane-of-array irradiance now, W/m².
    #[prop(default)]
    pub now: Prop<f64>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Global horizontal irradiance each hour.
    #[prop(default)]
    pub global: Prop<Vec<f64>>,
    /// Plane-of-array irradiance each hour.
    #[prop(default)]
    pub plane: Prop<Vec<f64>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<IrradianceChartVariant>,
}

/// The looks of [`IrradianceChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IrradianceChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// sunlight on the site: the irradiance now on a dial, and global and plane-of-array irradiance through the day.
#[component]
pub fn IrradianceChart(props: IrradianceChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::IR_NOW()).value(props.now).max(1400.0).unit(copy::IR_UNIT()).marks(split(copy::IR_MARKS())).variant(GaugeChartVariant::Arc)
                )
                .child(
                    line_chart().label(copy::IR_TITLE()).series(split(copy::IR_SERIES())).values(Prop::bind(move || vec![props.global.get(), props.plane.get()])).ticks(props.hours).unit(copy::IR_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { IrradianceChartVariant::Line => LineChartVariant::Line, IrradianceChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
