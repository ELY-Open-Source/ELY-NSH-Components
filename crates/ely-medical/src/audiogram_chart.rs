//! 0888 AudiogramChart: a hearing test: each ear's threshold in decibels across the test frequencies as lines, each ear's average loss, and the hearing band that average falls in. (compose 7c58d73b)

use ely_nsh_base::{LineChartVariant, PanelVariant, kpi_strip, line_chart, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AudiogramChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AudiogramChartProps {
    /// The test frequencies.
    #[prop(default)]
    pub frequencies: Prop<Vec<SharedString>>,
    /// The right ear's thresholds in dB HL.
    #[prop(default)]
    pub right: Prop<Vec<f64>>,
    /// The left ear's thresholds in dB HL.
    #[prop(default)]
    pub left: Prop<Vec<f64>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<AudiogramChartVariant>,
}

/// The looks of [`AudiogramChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AudiogramChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// a hearing test: each ear's threshold in decibels across the test frequencies as lines, each ear's average loss, and the hearing band that average falls in.
#[component]
pub fn AudiogramChart(props: AudiogramChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mean = |v: &Vec<f64>| if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 };
            let band = move |db: f64| split(copy::AU_BANDS())[if db <= 25.0 { 0 } else if db <= 40.0 { 1 } else if db <= 70.0 { 2 } else { 3 }].clone();
            panel().title(copy::AU_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    kpi_strip().label(copy::AU_AVERAGES()).items(split(copy::AU_EARS()))
                        .values(Prop::bind(move || { let (r, l) = (props.right.with(mean), props.left.with(mean)); vec![SharedString::from(format!("{r:.0} dB · {}", band(r))), SharedString::from(format!("{l:.0} dB · {}", band(l)))] }))
                )
                .child(
                    line_chart().label(copy::AU_CHART()).series(split(copy::AU_EARS())).ticks(props.frequencies).unit(copy::AU_DB())
                        .values(Prop::bind(move || vec![props.right.get(), props.left.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { AudiogramChartVariant::Line => LineChartVariant::Line, AudiogramChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
