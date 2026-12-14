//! 2337 BmsOverview: the battery management system at a glance: the state of charge, the pack's voltage, current, power and hottest cell, and the active warnings. (compose df1b3680)

use ely_nsh_base::{BatteryGaugeVariant, KpiStripVariant, ListVariant, PanelVariant, Size, battery_gauge, kpi_strip, list, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BmsOverview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BmsOverviewProps {
    /// The state of charge, 0 to 1.
    #[prop(default)]
    pub soc: Prop<f32>,
    /// Charging.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// Voltage, current, power and the hottest cell.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// The active warnings.
    #[prop(default)]
    pub warnings: Prop<Vec<SharedString>>,
    /// Cells or a bar.
    #[prop(default)]
    pub variant: Prop<BmsOverviewVariant>,
}

/// The looks of [`BmsOverview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BmsOverviewVariant {
    /// Cells.
    #[default]
    Cells,
    /// A bar.
    Bar,
}

/// the battery management system at a glance: the state of charge, the pack's voltage, current, power and hottest cell, and the active warnings.
#[component]
pub fn BmsOverview(props: BmsOverviewProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::BO_TITLE()).meta(copy::BO_META()).variant(PanelVariant::Ruled)
                .child(
                    battery_gauge().label(copy::BO_SOC()).value(props.soc).charging(props.charging).labels(split(copy::BO_GAUGE()))
                        .variant(Prop::bind(move || match props.variant.get() { BmsOverviewVariant::Cells => BatteryGaugeVariant::Cells, BmsOverviewVariant::Bar => BatteryGaugeVariant::Bar }))
                )
                .child(
                    kpi_strip().label(copy::BO_READINGS()).items(split(copy::BO_ITEMS())).values(props.readings).variant(KpiStripVariant::Strip)
                )
                .child(
                    list().label(copy::BO_WARNINGS()).items(props.warnings).empty(copy::BO_NONE()).variant(ListVariant::Rows).size(Size::Small)
                )
        })
    })
}
