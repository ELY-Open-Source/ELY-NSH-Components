//! 1223 RateLimitPanel: how close a client is to its rate limit: requests used on a gauge, what is left, the limit, window and reset, and the request rate over time. (compose 849b3d11)

use ely_nsh_base::{DescriptionListVariant, GaugeChartVariant, LineChartVariant, Size, StackVariant, description_list, gauge_chart, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RateLimitPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RateLimitPanelProps {
    /// Requests allowed per window.
    #[prop(default)]
    pub limit: Prop<u32>,
    /// Requests used in this window.
    #[prop(default)]
    pub used: Prop<u32>,
    /// Seconds until the window resets.
    #[prop(default)]
    pub reset: Prop<u32>,
    /// Requests per minute, oldest first.
    #[prop(default)]
    pub history: Prop<Vec<f64>>,
    /// The time of each reading.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<RateLimitPanelVariant>,
}

/// The looks of [`RateLimitPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RateLimitPanelVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// how close a client is to its rate limit: requests used on a gauge, what is left, the limit, window and reset, and the request rate over time.
#[component]
pub fn RateLimitPanel(props: RateLimitPanelProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let left = move || props.limit.get().saturating_sub(props.used.get());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::RT_USED()).value(Prop::bind(move || props.used.get() as f64)).max(Prop::bind(move || props.limit.get().max(1) as f64)).unit(copy::RT_UNIT()).marks(split(copy::RT_MARKS())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { RateLimitPanelVariant::Arc => GaugeChartVariant::Arc, RateLimitPanelVariant::Meter => GaugeChartVariant::Meter }))
                        )
                        .child(
                            description_list().title(copy::RT_TITLE()).terms(split(copy::RT_TERMS())).variant(DescriptionListVariant::Rows)
                                .details(Prop::bind(move || vec![SharedString::from(props.limit.get().to_string()), SharedString::from(left().to_string()), SharedString::from(copy::RT_RESET().replace("{n}", &props.reset.get().to_string()))]))
                        )
                )
                .child(
                    line_chart().label(copy::RT_LABEL()).series(vec![SharedString::from(copy::RT_SERIES())]).values(Prop::bind(move || vec![props.history.get()])).ticks(props.ticks).unit(copy::RT_RATE()).variant(LineChartVariant::Area)
                )
        })
    })
}
