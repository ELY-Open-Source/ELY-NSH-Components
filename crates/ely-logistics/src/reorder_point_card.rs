//! 0746 ReorderPointCard: when to reorder a SKU: stock on hand with its trend, a gauge with the reorder point marked against the maximum, the planning figures, and a reorder key that lights below the point. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CardVariant, DescriptionListVariant, GaugeChartVariant, StackVariant, StatCardVariant, button, card, description_list, gauge_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReorderPointCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReorderPointCardProps {
    /// The SKU.
    #[prop(default)]
    pub sku: Prop<SharedString>,
    /// Units on hand.
    #[prop(default)]
    pub stock: Prop<f64>,
    /// The reorder point.
    #[prop(default)]
    pub point: Prop<f64>,
    /// The most it should hold.
    #[prop(default)]
    pub most: Prop<f64>,
    /// Lead time, daily use and order quantity.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// On hand for recent days.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// An arc or meter gauge.
    #[prop(default)]
    pub variant: Prop<ReorderPointCardVariant>,
}

/// The looks of [`ReorderPointCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReorderPointCardVariant {
    /// An arc gauge.
    #[default]
    Arc,
    /// A meter gauge.
    Meter,
}

/// What a [`ReorderPointCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReorderPointCardEvent {
    /// A reorder was asked for.
    Reorder,
}

/// when to reorder a SKU: stock on hand with its trend, a gauge with the reorder point marked against the maximum, the planning figures, and a reorder key that lights below the point.
#[component]
pub fn ReorderPointCard(props: ReorderPointCardProps, cx: Scope<ReorderPointCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let low = move || props.stock.get() <= props.point.get();
            card().title(props.sku).meta(Prop::bind(move || SharedString::from(copy::RP_POINT().replace("{n}", &format!("{:.0}", props.point.get()))))).variant(CardVariant::Outline)
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            stat_card().label(copy::RP_ON_HAND()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.stock.get())))).up(copy::RP_UP()).down(copy::RP_DOWN()).trend(props.trend).variant(StatCardVariant::Plate)
                        )
                        .child(
                            gauge_chart().label(copy::RP_GAUGE()).value(props.stock).max(props.most).unit(copy::RP_UNIT()).marks(split(copy::RP_MARKS()))
                                .variant(Prop::bind(move || match props.variant.get() { ReorderPointCardVariant::Arc => GaugeChartVariant::Arc, ReorderPointCardVariant::Meter => GaugeChartVariant::Meter }))
                        )
                )
                .child(
                    description_list().title(copy::RP_PLAN()).terms(split(copy::RP_TERMS())).details(props.details).variant(DescriptionListVariant::Cells)
                )
                .child(
                    button().label(copy::RP_REORDER()).variant(Prop::bind(move || if low() { ButtonVariant::Primary } else { ButtonVariant::Outline })).on_press(move || cx.emit(ReorderPointCardEvent::Reorder))
                )
        })
    })
}
