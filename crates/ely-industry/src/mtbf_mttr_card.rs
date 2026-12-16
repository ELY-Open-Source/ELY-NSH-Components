//! 2219 MtbfMttrCard: reliability in two cards: mean time between failures and mean time to repair, each with its change and trend over the period. (compose 247baaca)

use ely_nsh_base::{StackVariant, StatCardVariant, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MtbfMttrCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MtbfMttrCardProps {
    /// Mean time between failures, in hours.
    #[prop(default)]
    pub mtbf: Prop<f64>,
    /// Mean time to repair, in hours.
    #[prop(default)]
    pub mttr: Prop<f64>,
    /// MTBF over the period.
    #[prop(default)]
    pub mtbf_trend: Prop<Vec<f32>>,
    /// MTTR over the period.
    #[prop(default)]
    pub mttr_trend: Prop<Vec<f32>>,
    /// The period.
    #[prop(default)]
    pub period: Prop<SharedString>,
    /// Plate or ink.
    #[prop(default)]
    pub variant: Prop<MtbfMttrCardVariant>,
}

/// The looks of [`MtbfMttrCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MtbfMttrCardVariant {
    /// Plates.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// reliability in two cards: mean time between failures and mean time to repair, each with its change and trend over the period.
#[component]
pub fn MtbfMttrCard(props: MtbfMttrCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let delta = |t: Vec<f32>| { let d = t.last().copied().unwrap_or(0.0) - t.first().copied().unwrap_or(0.0); SharedString::from(format!("{d:+.1}")) };
            stack().variant(StackVariant::Row)
                .child(
                    stat_card().label(copy::MM_MTBF()).value(Prop::bind(move || SharedString::from(copy::MM_HOURS().replace("{n}", &format!("{:.0}", props.mtbf.get())))))
                        .delta(Prop::bind(move || delta(props.mtbf_trend.get()))).up(copy::MM_BETTER()).down(copy::MM_WORSE()).period(props.period).trend(props.mtbf_trend)
                        .variant(Prop::bind(move || match props.variant.get() { MtbfMttrCardVariant::Plate => StatCardVariant::Plate, MtbfMttrCardVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    stat_card().label(copy::MM_MTTR()).value(Prop::bind(move || SharedString::from(copy::MM_HOURS().replace("{n}", &format!("{:.1}", props.mttr.get())))))
                        .delta(Prop::bind(move || delta(props.mttr_trend.get()))).up(copy::MM_WORSE()).down(copy::MM_BETTER()).period(props.period).trend(props.mttr_trend)
                        .variant(Prop::bind(move || match props.variant.get() { MtbfMttrCardVariant::Plate => StatCardVariant::Plate, MtbfMttrCardVariant::Ink => StatCardVariant::Ink }))
                )
        })
    })
}
