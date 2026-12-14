//! 2316 SystemLambda: the system marginal price: the price now in a window, the unit that sets it, and the price for each interval in bars. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, SegmentDisplayVariant, StackVariant, TextVariant, bar_chart, segment_display, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SystemLambda`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SystemLambdaProps {
    /// The price now.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// The unit that sets it.
    #[prop(default)]
    pub marginal: Prop<SharedString>,
    /// The intervals.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The price in each interval.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// LEDs or an LCD.
    #[prop(default)]
    pub variant: Prop<SystemLambdaVariant>,
}

/// The looks of [`SystemLambda`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SystemLambdaVariant {
    /// LEDs.
    #[default]
    Led,
    /// An LCD.
    Lcd,
}

/// the system marginal price: the price now in a window, the unit that sets it, and the price for each interval in bars.
#[component]
pub fn SystemLambda(props: SystemLambdaProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::SL_NOW()).value(props.price).unit(copy::SL_UNIT()).places(6)
                                .variant(Prop::bind(move || match props.variant.get() { SystemLambdaVariant::Led => SegmentDisplayVariant::Led, SystemLambdaVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::SL_MARGINAL().replace("{unit}", &props.marginal.get())))).variant(TextVariant::Muted)
                        )
                )
                .child(
                    bar_chart().label(copy::SL_TITLE()).series(split(copy::SL_SERIES())).values(Prop::bind(move || vec![props.prices.get()])).categories(props.ticks).unit(copy::SL_UNIT()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
