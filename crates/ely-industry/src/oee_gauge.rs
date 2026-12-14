//! 2206 OeeGauge: overall equipment effectiveness: the OEE on a gauge against its target, and availability, performance and quality as the bars that make it. (compose 0b56c0d9)

use ely_nsh_base::{CaptionVariant, GaugeChartVariant, Size, StackVariant, caption, gauge_chart, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OeeGauge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OeeGaugeProps {
    /// Availability, 0 to 100 percent.
    #[prop(default)]
    pub availability: Prop<f64>,
    /// Performance, 0 to 100 percent.
    #[prop(default)]
    pub performance: Prop<f64>,
    /// Quality, 0 to 100 percent.
    #[prop(default)]
    pub quality: Prop<f64>,
    /// The OEE target, 0 to 100 percent.
    #[prop(default)]
    pub target: Prop<f64>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<OeeGaugeVariant>,
}

/// The looks of [`OeeGauge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OeeGaugeVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// overall equipment effectiveness: the OEE on a gauge against its target, and availability, performance and quality as the bars that make it.
#[component]
pub fn OeeGauge(props: OeeGaugeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let oee = move || props.availability.get() * props.performance.get() * props.quality.get() / 10_000.0;
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::OE_TITLE()).value(Prop::bind(oee)).max(100.0).unit(copy::OE_UNIT()).marks(split(copy::OE_ENDS()))
                        .variant(Prop::bind(move || match props.variant.get() { OeeGaugeVariant::Arc => GaugeChartVariant::Arc, OeeGaugeVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::OE_TARGET().replace("{n}", &format!("{:.0}", props.target.get())))))
                )
                .child(
                    progress_bar().label(copy::OE_AVAILABILITY()).value(props.availability).format(copy::OE_PERCENT()).size(Size::Small)
                )
                .child(
                    progress_bar().label(copy::OE_PERFORMANCE()).value(props.performance).format(copy::OE_PERCENT()).size(Size::Small)
                )
                .child(
                    progress_bar().label(copy::OE_QUALITY()).value(props.quality).format(copy::OE_PERCENT()).size(Size::Small)
                )
        })
    })
}
