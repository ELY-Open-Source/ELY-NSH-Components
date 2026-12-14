//! 0796 RouteProgressBar: how far through the route: one lamp per stop lit as each is done, stops done and left, and the time back at the depot. (compose ad5a89da)

use ely_nsh_base::{KpiStripVariant, LedBarVariant, StackVariant, kpi_strip, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RouteProgressBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RouteProgressBarProps {
    /// Stops done.
    #[prop(default)]
    pub done: Prop<u32>,
    /// Stops on the route.
    #[prop(default)]
    pub total: Prop<u32>,
    /// When the van is due back.
    #[prop(default)]
    pub back: Prop<SharedString>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<RouteProgressBarVariant>,
}

/// The looks of [`RouteProgressBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RouteProgressBarVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// how far through the route: one lamp per stop lit as each is done, stops done and left, and the time back at the depot.
#[component]
pub fn RouteProgressBar(props: RouteProgressBarProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_bar().label(copy::RB_LABEL()).segments(Prop::bind(move || props.total.get().clamp(1, 40)))
                        .value(Prop::bind(move || props.done.get() as f32 / props.total.get().max(1) as f32))
                        .readout(Prop::bind(move || SharedString::from(copy::RB_READOUT().replace("{done}", &props.done.get().to_string()).replace("{total}", &props.total.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { RouteProgressBarVariant::Block => LedBarVariant::Block, RouteProgressBarVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    kpi_strip().label(copy::RB_READINGS()).items(split(copy::RB_NAMES())).variant(KpiStripVariant::Strip)
                        .values(Prop::bind(move || vec![SharedString::from(props.done.get().to_string()), SharedString::from(props.total.get().saturating_sub(props.done.get()).to_string()), props.back.get()]))
                )
        })
    })
}
