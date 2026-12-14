//! 0772 FuelCostPanel: what fuel costs the fleet: the total for the period picked on a segment, cost per kilometre with its trend, and each vehicle's spend as bars. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, Size, StackVariant, StatCardVariant, bar_chart, number_display, segmented_control, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FuelCostPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FuelCostPanelProps {
    /// The vehicles.
    #[prop(default)]
    pub vehicles: Prop<Vec<SharedString>>,
    /// Each period's spend per vehicle: week, month, quarter.
    #[prop(default)]
    pub spend: Prop<Vec<Vec<f64>>>,
    /// Cost per kilometre for each period.
    #[prop(default)]
    pub per_km: Prop<Vec<SharedString>>,
    /// Cost per kilometre over recent weeks.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Plate or ink figure.
    #[prop(default)]
    pub variant: Prop<FuelCostPanelVariant>,
}

/// The looks of [`FuelCostPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FuelCostPanelVariant {
    /// A plate figure.
    #[default]
    Plate,
    /// An ink figure.
    Ink,
}

/// What a [`FuelCostPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FuelCostPanelEvent {
    /// The period changed.
    #[args(period)]
    Period(u32),
}

/// what fuel costs the fleet: the total for the period picked on a segment, cost per kilometre with its trend, and each vehicle's spend as bars.
#[component]
pub fn FuelCostPanel(props: FuelCostPanelProps, cx: Scope<FuelCostPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let period = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let now = move || props.spend.with(|s| s.get(period.get() as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::FC_PERIOD()).items(split(copy::FC_PERIODS())).value(Prop::bind(move || period.get())).on_change(move |i: &u32| { period.set(*i); cx.emit(FuelCostPanelEvent::Period(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            number_display().label(copy::FC_TOTAL()).value(Prop::bind(move || now().iter().sum::<f64>())).decimals(2).unit(props.currency).size(Size::Large)
                        )
                        .child(
                            stat_card().label(copy::FC_PER_KM()).value(Prop::bind(move || props.per_km.with(|p| p.get(period.get() as usize).cloned().unwrap_or_default()))).up(copy::FC_UP()).down(copy::FC_DOWN()).trend(props.trend)
                                .variant(Prop::bind(move || match props.variant.get() { FuelCostPanelVariant::Plate => StatCardVariant::Plate, FuelCostPanelVariant::Ink => StatCardVariant::Ink }))
                        )
                )
                .child(
                    bar_chart().label(copy::FC_CHART()).series(split(copy::FC_SERIES())).categories(props.vehicles).values(Prop::bind(move || vec![now()])).unit(props.currency).variant(BarChartVariant::Grouped)
                )
        })
    })
}
