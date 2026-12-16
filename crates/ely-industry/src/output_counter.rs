//! 2226 OutputCounter: parts made against the plan: the count on wheels, the share of the target on a ring, and the rate per hour. (compose 247baaca)

use ely_nsh_base::{CaptionVariant, CounterVariant, Size, StackVariant, caption, counter, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutputCounter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutputCounterProps {
    /// Parts made.
    #[prop(default)]
    pub count: Prop<u32>,
    /// Parts planned.
    #[prop(default)]
    pub target: Prop<u32>,
    /// Parts per hour.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// Cells or ink wheels.
    #[prop(default)]
    pub variant: Prop<OutputCounterVariant>,
}

/// The looks of [`OutputCounter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutputCounterVariant {
    /// Cells.
    #[default]
    Cells,
    /// Ink.
    Ink,
}

/// parts made against the plan: the count on wheels, the share of the target on a ring, and the rate per hour.
#[component]
pub fn OutputCounter(props: OutputCounterProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    counter().label(copy::OC_MADE()).value(props.count).places(5u32).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { OutputCounterVariant::Cells => CounterVariant::Cells, OutputCounterVariant::Ink => CounterVariant::Ink }))
                )
                .child(
                    progress_ring().label(copy::OC_PLAN()).value(Prop::bind(move || { let t = props.target.get(); if t == 0 { 0.0 } else { (props.count.get() as f64 / t as f64 * 100.0).min(100.0) } })).format(copy::OC_PERCENT())
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            caption().variant(CaptionVariant::Figure).text(Prop::bind(move || SharedString::from(copy::OC_OF().replace("{n}", &props.target.get().to_string()))))
                        )
                        .child(
                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::OC_RATE().replace("{n}", &format!("{:.0}", props.rate.get())))))
                        )
                )
        })
    })
}
