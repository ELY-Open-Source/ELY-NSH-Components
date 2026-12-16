//! 0508 TransferLimitsCard: how much of each transfer limit is used: today's on a gauge, each limit on its own bar, a higher limit one key away. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, GaugeChartVariant, PanelVariant, ProgressBarVariant, StackVariant, button, gauge_chart, panel, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransferLimitsCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransferLimitsCardProps {
    /// Used today, this transfer and this month.
    #[prop(default)]
    pub used: Prop<Vec<f64>>,
    /// The daily, per-transfer and monthly limits.
    #[prop(default)]
    pub limits: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Arc or meter gauge.
    #[prop(default)]
    pub variant: Prop<TransferLimitsCardVariant>,
}

/// The looks of [`TransferLimitsCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransferLimitsCardVariant {
    /// An arc gauge.
    #[default]
    Arc,
    /// A meter gauge.
    Meter,
}

/// What a [`TransferLimitsCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransferLimitsCardEvent {
    /// A higher limit was asked for.
    Raise,
}

/// how much of each transfer limit is used: today's on a gauge, each limit on its own bar, a higher limit one key away.
#[component]
pub fn TransferLimitsCard(props: TransferLimitsCardProps, cx: Scope<TransferLimitsCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let bars = dynamic(move || stack().variant(StackVariant::Column).children(ely_nsh_base::copy::parts(copy::LM_NAMES()).into_iter().enumerate().map(|(i, name)| {
                let (u, l) = (props.used.with(|v| v.get(i).copied().unwrap_or_default()), props.limits.with(|v| v.get(i).copied().unwrap_or_default()));
                progress_bar().label(name).value(if l > 0.0 { (u / l * 100.0).min(100.0) } else { 0.0 }).format(copy::LM_USED()).variant(ProgressBarVariant::Fill)
            })).into_element());
            panel().title(copy::LM_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    gauge_chart().label(copy::LM_TODAY()).unit(props.currency).marks(ely_nsh_base::copy::parts(copy::LM_MARKS()).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .value(Prop::bind(move || props.used.with(|v| v.first().copied().unwrap_or_default()))).max(Prop::bind(move || props.limits.with(|v| v.first().copied().unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { TransferLimitsCardVariant::Arc => GaugeChartVariant::Arc, TransferLimitsCardVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    bars
                )
                .child(
                    button().label(copy::LM_RAISE()).variant(ButtonVariant::Link).on_press(move || cx.emit(TransferLimitsCardEvent::Raise))
                )
        })
    })
}
