//! 1694 ChargingCurve: the charging power against the charge so far, with the peak, average and energy added beside it. (compose eaaaed5c)

use ely_nsh_base::{DescriptionListVariant, FrameVariant, LineChartVariant, StackVariant, description_list, frame, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargingCurve`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargingCurveProps {
    /// The power at each step of charge, in kW.
    #[prop(default)]
    pub power: Prop<Vec<f64>>,
    /// The charge at each step.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The peak, average and energy added, as shown.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// A line or area curve.
    #[prop(default)]
    pub variant: Prop<ChargingCurveVariant>,
}

/// The looks of [`ChargingCurve`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargingCurveVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// the charging power against the charge so far, with the peak, average and energy added beside it.
#[component]
pub fn ChargingCurve(props: ChargingCurveProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            frame().tag(copy::CV_TAG()).variant(FrameVariant::Ruler)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            line_chart().label(copy::CV_LABEL()).series(vec![SharedString::from(copy::CV_SERIES())]).values(Prop::bind(move || vec![props.power.get()])).ticks(props.ticks).unit(copy::CV_UNIT())
                                .variant(Prop::bind(move || match props.variant.get() { ChargingCurveVariant::Line => LineChartVariant::Line, ChargingCurveVariant::Area => LineChartVariant::Area }))
                        )
                        .child(
                            description_list().title(copy::CV_SESSION()).terms(split(copy::CV_TERMS())).details(props.details).variant(DescriptionListVariant::Cells)
                        )
                )
        })
    })
}
