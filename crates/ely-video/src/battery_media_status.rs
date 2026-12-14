//! 1456 BatteryMediaStatus: power and space: the battery with its charge, the card's fill, and the recording time left. (compose dd463052)

use ely_nsh_base::{BatteryGaugeVariant, ProgressBarVariant, Size, StackVariant, TextVariant, battery_gauge, progress_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BatteryMediaStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BatteryMediaStatusProps {
    /// The battery charge, 0 to 1.
    #[prop(default)]
    pub charge: Prop<f32>,
    /// It charges.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// The card's fill, 0 to 100.
    #[prop(default)]
    pub used: Prop<f64>,
    /// The recording time left, as shown.
    #[prop(default)]
    pub left: Prop<SharedString>,
    /// Cells or bar battery.
    #[prop(default)]
    pub variant: Prop<BatteryMediaStatusVariant>,
}

/// The looks of [`BatteryMediaStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BatteryMediaStatusVariant {
    /// A battery of cells.
    #[default]
    Cells,
    /// A bar battery.
    Bar,
}

/// power and space: the battery with its charge, the card's fill, and the recording time left.
#[component]
pub fn BatteryMediaStatus(props: BatteryMediaStatusProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    battery_gauge().label(copy::BM_BATTERY()).value(props.charge).charging(props.charging).labels(split(copy::BM_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { BatteryMediaStatusVariant::Cells => BatteryGaugeVariant::Cells, BatteryMediaStatusVariant::Bar => BatteryGaugeVariant::Bar }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            progress_bar().label(copy::BM_CARD()).value(props.used).format(copy::BM_PERCENT()).variant(ProgressBarVariant::Fill).size(Size::Small)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::BM_LEFT().replace("{left}", &props.left.get()))))
                        )
                )
        })
    })
}
