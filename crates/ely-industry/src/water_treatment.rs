//! 2284 WaterTreatment: the water treatment train: the stage the water is at, the readings for pH, turbidity and chlorine, and turbidity over the shift. (compose 247baaca)

use ely_nsh_base::{DescriptionListVariant, LineChartVariant, StackVariant, StepIndicatorVariant, description_list, line_chart, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaterTreatment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaterTreatmentProps {
    /// The stage the batch is at.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// pH, turbidity and chlorine.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// Each hour.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Turbidity each hour.
    #[prop(default)]
    pub turbidity: Prop<Vec<f64>>,
    /// Stops or numbered.
    #[prop(default)]
    pub variant: Prop<WaterTreatmentVariant>,
}

/// The looks of [`WaterTreatment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaterTreatmentVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered.
    Numbered,
}

/// the water treatment train: the stage the water is at, the readings for pH, turbidity and chlorine, and turbidity over the shift.
#[component]
pub fn WaterTreatment(props: WaterTreatmentProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(split(copy::WR_STAGES())).value(props.stage).step_label(copy::WR_STEP()).complete(copy::WR_DONE()).current(copy::WR_NOW()).upcoming(copy::WR_NEXT())
                        .variant(Prop::bind(move || match props.variant.get() { WaterTreatmentVariant::Stops => StepIndicatorVariant::Stops, WaterTreatmentVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    description_list().title(copy::WR_READINGS()).terms(split(copy::WR_TERMS())).details(props.readings).variant(DescriptionListVariant::Cells)
                )
                .child(
                    line_chart().label(copy::WR_TREND()).series(split(copy::WR_SERIES())).ticks(props.ticks).unit(copy::WR_NTU()).values(Prop::bind(move || vec![props.turbidity.get()])).variant(LineChartVariant::Area)
                )
        })
    })
}
