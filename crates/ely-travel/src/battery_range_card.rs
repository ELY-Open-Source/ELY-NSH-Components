//! 1775 BatteryRangeCard: how far the charge will go: the battery charging or not, the range and ride time left, and a warning when it is low. (compose f117ead0)

use ely_nsh_base::{BatteryGaugeVariant, CalloutVariant, DescriptionListVariant, PanelVariant, Size, SpacerVariant, StackVariant, battery_gauge, callout, description_list, panel, spacer, stack};
use nsh_core::prelude::*;

use crate::copy;

const LOW: f32 = 0.2;

/// The props of [`BatteryRangeCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BatteryRangeCardProps {
    /// The battery, 0 to 1.
    #[prop(default)]
    pub charge: Prop<f32>,
    /// The battery is charging.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// Range and ride time left, as shown.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Cells or a bar.
    #[prop(default)]
    pub variant: Prop<BatteryRangeCardVariant>,
}

/// The looks of [`BatteryRangeCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BatteryRangeCardVariant {
    /// Battery cells.
    #[default]
    Cells,
    /// A battery bar.
    Bar,
}

/// how far the charge will go: the battery charging or not, the range and ride time left, and a warning when it is low.
#[component]
pub fn BatteryRangeCard(props: BatteryRangeCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let warn = dynamic(move || if props.charge.get() < LOW { callout().title(copy::BR_LOW()).body(copy::BR_LOW_BODY()).variant(CalloutVariant::Warning).into_element() } else { spacer().variant(SpacerVariant::Blank).into_element() });
            panel().title(copy::BR_TITLE()).meta(Prop::bind(move || SharedString::from(copy::BR_PERCENT().replace("{value}", &format!("{:.0}", props.charge.get() * 100.0))))).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            battery_gauge().label(copy::BR_BATTERY()).value(props.charge).charging(props.charging).labels(split(copy::BR_WORDS())).size(Size::Large)
                                .variant(Prop::bind(move || match props.variant.get() { BatteryRangeCardVariant::Cells => BatteryGaugeVariant::Cells, BatteryRangeCardVariant::Bar => BatteryGaugeVariant::Bar }))
                        )
                        .child(
                            description_list().title(copy::BR_LEFT()).terms(split(copy::BR_TERMS())).details(props.details).variant(DescriptionListVariant::Rows)
                        )
                )
                .child(
                    warn
                )
        })
    })
}
