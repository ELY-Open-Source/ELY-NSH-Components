//! 2329 GenerationForecast: the generation forecast: the horizon to show, and the P90, P50 and P10 forecasts across it. (compose df1b3680)

use ely_nsh_base::{LineChartVariant, PanelVariant, Size, line_chart, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GenerationForecast`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GenerationForecastProps {
    /// The intervals.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The P90, P50 and P10 forecasts, one value per interval.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The horizon shown.
    #[prop(default)]
    pub horizon: Prop<u32>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<GenerationForecastVariant>,
}

/// The looks of [`GenerationForecast`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GenerationForecastVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`GenerationForecast`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GenerationForecastEvent {
    /// The horizon changed.
    #[args(horizon)]
    Horizon(u32),
}

/// the generation forecast: the horizon to show, and the P90, P50 and P10 forecasts across it.
#[component]
pub fn GenerationForecast(props: GenerationForecastProps, cx: Scope<GenerationForecastEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::GF_TITLE()).variant(PanelVariant::Inset)
                .child(
                    line_chart().label(copy::GF_TITLE()).series(split(copy::GF_SERIES())).values(props.values).ticks(props.ticks).unit(copy::GF_MW())
                        .variant(Prop::bind(move || match props.variant.get() { GenerationForecastVariant::Line => LineChartVariant::Line, GenerationForecastVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    segmented_control().label(copy::GF_HORIZON()).items(split(copy::GF_HORIZONS())).value(props.horizon).size(Size::Small).on_change(move |i: &u32| cx.emit(GenerationForecastEvent::Horizon(*i)))
                )
        })
    })
}
