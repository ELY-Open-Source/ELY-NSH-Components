//! 1066 MetricTile: one figure on a dashboard: its reading, the change against the period before with a trace, and a key that pins how the figure is counted. (compose ffc44666)

use ely_nsh_base::{Size, StackVariant, StatCardVariant, stack, stat_card, tooltip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MetricTile`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MetricTileProps {
    /// What the figure is.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The reading with its unit.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The change, signed; empty shows none.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// What the change is measured against.
    #[prop(default)]
    pub period: Prop<SharedString>,
    /// Recent values, oldest first.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// How the figure is counted.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// A plate or ink tile.
    #[prop(default)]
    pub variant: Prop<MetricTileVariant>,
}

/// The looks of [`MetricTile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MetricTileVariant {
    /// A plate.
    #[default]
    Plate,
    /// An ink tile.
    Ink,
}

/// one figure on a dashboard: its reading, the change against the period before with a trace, and a key that pins how the figure is counted.
#[component]
pub fn MetricTile(props: MetricTileProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(props.label).value(props.value).delta(props.delta).up(copy::MT_UP()).down(copy::MT_DOWN()).period(props.period).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { MetricTileVariant::Plate => StatCardVariant::Plate, MetricTileVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    tooltip().label(copy::MT_ABOUT()).text(props.note).size(Size::Small)
                )
        })
    })
}
