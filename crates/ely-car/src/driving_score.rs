//! 1722 DrivingScore: the driving score as a ring, and a radar of how smooth the acceleration, braking, cornering and speed were. (compose eaaaed5c)

use ely_nsh_base::{ProgressRingVariant, RadarChartVariant, Size, StackVariant, progress_ring, radar_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DrivingScore`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DrivingScoreProps {
    /// The score, 0 to 100.
    #[prop(default)]
    pub score: Prop<f64>,
    /// Acceleration, braking, cornering and speed, each 0 to 5.
    #[prop(default)]
    pub parts: Prop<Vec<f64>>,
    /// A filled or outline radar.
    #[prop(default)]
    pub variant: Prop<DrivingScoreVariant>,
}

/// The looks of [`DrivingScore`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DrivingScoreVariant {
    /// A filled radar.
    #[default]
    Filled,
    /// An outline radar.
    Outline,
}

/// the driving score as a ring, and a radar of how smooth the acceleration, braking, cornering and speed were.
#[component]
pub fn DrivingScore(props: DrivingScoreProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    progress_ring().label(copy::DV_SCORE()).value(props.score).format(copy::DV_READ()).variant(ProgressRingVariant::Segments).size(Size::Large)
                )
                .child(
                    radar_chart().label(copy::DV_LABEL()).axes(split(copy::DV_AXES())).series(vec![SharedString::from(copy::DV_SERIES())]).values(Prop::bind(move || vec![props.parts.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { DrivingScoreVariant::Filled => RadarChartVariant::Filled, DrivingScoreVariant::Outline => RadarChartVariant::Outline }))
                )
        })
    })
}
