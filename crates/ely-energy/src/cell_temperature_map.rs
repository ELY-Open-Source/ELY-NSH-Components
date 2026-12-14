//! 2339 CellTemperatureMap: cell temperatures: each module's sensors in a heat table with totals, and a lamp once any sensor runs hot. (compose df1b3680)

use ely_nsh_base::{LedIndicatorVariant, PivotTableVariant, StackVariant, led_indicator, pivot_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CellTemperatureMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CellTemperatureMapProps {
    /// The modules.
    #[prop(default)]
    pub modules: Prop<Vec<SharedString>>,
    /// The sensors in a module.
    #[prop(default)]
    pub sensors: Prop<Vec<SharedString>>,
    /// Each sensor's temperature, one list per module.
    #[prop(default)]
    pub temperatures: Prop<Vec<Vec<f64>>>,
    /// The temperature that counts as hot.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// Heat or plain.
    #[prop(default)]
    pub variant: Prop<CellTemperatureMapVariant>,
}

/// The looks of [`CellTemperatureMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CellTemperatureMapVariant {
    /// Heat.
    #[default]
    Heat,
    /// Plain.
    Plain,
}

/// What a [`CellTemperatureMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CellTemperatureMapEvent {
    /// A module was opened.
    #[args(module)]
    Open(u32),
}

/// cell temperatures: each module's sensors in a heat table with totals, and a lamp once any sensor runs hot.
#[component]
pub fn CellTemperatureMap(props: CellTemperatureMapProps, cx: Scope<CellTemperatureMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::CT_HOT()).lit(Prop::bind(move || props.temperatures.with(|t| t.iter().flatten().any(|v| *v >= props.limit.get())))).on(copy::CT_YES()).off(copy::CT_NO()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    pivot_table().label(copy::CT_TITLE()).row_field(copy::CT_ROWS()).column_field(copy::CT_COLUMNS()).rows(props.modules).columns(props.sensors).values(props.temperatures).total(copy::CT_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { CellTemperatureMapVariant::Heat => PivotTableVariant::Heat, CellTemperatureMapVariant::Plain => PivotTableVariant::Plain }))
                        .on_select(move |i: &u32| cx.emit(CellTemperatureMapEvent::Open(*i)))
                )
        })
    })
}
