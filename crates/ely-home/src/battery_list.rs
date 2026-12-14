//! 1603 BatteryList: every battery device, each with its charge, the lowest first. (compose 7fde77d6)

use ely_nsh_base::{BatteryGaugeVariant, HeadingVariant, Size, StackVariant, TextVariant, battery_gauge, heading, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BatteryList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BatteryListProps {
    /// The devices.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each device's charge, 0 to 1.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Cells or bar gauges.
    #[prop(default)]
    pub variant: Prop<BatteryListVariant>,
}

/// The looks of [`BatteryList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BatteryListVariant {
    /// Cell gauges.
    #[default]
    Cells,
    /// Bar gauges.
    Bar,
}

/// every battery device, each with its charge, the lowest first.
#[component]
pub fn BatteryList(props: BatteryListProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || {
              let look = match props.variant.get() { BatteryListVariant::Cells => BatteryGaugeVariant::Cells, BatteryListVariant::Bar => BatteryGaugeVariant::Bar };
              let mut all = props.names.get().into_iter().zip(props.levels.get()).collect::<Vec<_>>();
              all.sort_by(|a, b| a.1.total_cmp(&b.1));
              stack().variant(StackVariant::Column).children(all.into_iter().map(move |(n, l)| stack().variant(StackVariant::Row)
                .child(text().text(n.clone()).variant(TextVariant::Body))
                .child(battery_gauge().label(n).value(l).labels(split(copy::BL_WORDS())).variant(look).size(Size::Small)).into_element()).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::BL_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
        })
    })
}
