//! 1691 ChargeStatus: the car charging now: the battery, the rate, the range added and the time to the limit in a strip, and a key to stop. (compose eaaaed5c)

use ely_nsh_base::{BatteryGaugeVariant, ButtonVariant, KpiStripVariant, Size, StackVariant, battery_gauge, button, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargeStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargeStatusProps {
    /// The charge, 0 to 1.
    #[prop(default)]
    pub charge: Prop<f32>,
    /// It is charging.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// The rate, range added and time to the limit, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Cells or bar battery.
    #[prop(default)]
    pub variant: Prop<ChargeStatusVariant>,
}

/// The looks of [`ChargeStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargeStatusVariant {
    /// Cells.
    #[default]
    Cells,
    /// A bar.
    Bar,
}

/// What a [`ChargeStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChargeStatusEvent {
    /// Stop was pressed.
    Stop,
}

/// the car charging now: the battery, the rate, the range added and the time to the limit in a strip, and a key to stop.
#[component]
pub fn ChargeStatus(props: ChargeStatusProps, cx: Scope<ChargeStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    battery_gauge().label(copy::CG_LABEL()).value(props.charge).charging(props.charging).labels(split(copy::CG_WORDS())).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { ChargeStatusVariant::Cells => BatteryGaugeVariant::Cells, ChargeStatusVariant::Bar => BatteryGaugeVariant::Bar }))
                )
                .child(
                    kpi_strip().label(copy::CG_FIGURES()).items(split(copy::CG_ITEMS())).values(props.figures).variant(KpiStripVariant::Strip)
                )
                .child(
                    button().label(copy::CG_STOP()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ChargeStatusEvent::Stop))
                )
        })
    })
}
