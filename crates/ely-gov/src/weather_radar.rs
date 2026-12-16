//! 2442 WeatherRadar: the weather radar loop: radar frames to step through with their times, and the rain scale beside them. (compose 5fb7f096)

use ely_nsh_base::{CarouselVariant, ChartLegendVariant, PanelVariant, carousel, chart_legend, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WeatherRadar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WeatherRadarProps {
    /// The radar frames, oldest first.
    #[prop(default)]
    pub frames: Prop<Vec<SharedString>>,
    /// Each frame's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The frame shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Full or peeking frames.
    #[prop(default)]
    pub variant: Prop<WeatherRadarVariant>,
}

/// The looks of [`WeatherRadar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WeatherRadarVariant {
    /// Full frames.
    #[default]
    Full,
    /// Peeking frames.
    Peek,
}

/// What a [`WeatherRadar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WeatherRadarEvent {
    /// Another frame was shown.
    #[args(frame)]
    Change(u32),
}

/// the weather radar loop: radar frames to step through with their times, and the rain scale beside them.
#[component]
pub fn WeatherRadar(props: WeatherRadarProps, cx: Scope<WeatherRadarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::WR_TITLE()).meta(Prop::bind(move || props.times.with(|t| t.get(props.value.get() as usize).cloned().unwrap_or_default()))).variant(PanelVariant::Ruled)
                .child(
                    carousel().label(copy::WR_LOOP()).images(props.frames).captions(props.times).value(props.value).labels(split(copy::WR_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { WeatherRadarVariant::Full => CarouselVariant::Full, WeatherRadarVariant::Peek => CarouselVariant::Peek }))
                        .on_change(move |i: &u32| cx.emit(WeatherRadarEvent::Change(*i)))
                )
                .child(
                    chart_legend().label(copy::WR_SCALE()).items(split(copy::WR_LEVELS())).hidden(copy::WR_HIDDEN()).variant(ChartLegendVariant::Row)
                )
        })
    })
}
