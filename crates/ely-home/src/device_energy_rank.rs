//! 1560 DeviceEnergyRank: the devices that used the most energy this month, each a bar scaled to the top one with its kWh. (compose 7fde77d6)

use ely_nsh_base::{HeadingVariant, ProgressBarVariant, Size, StackVariant, heading, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeviceEnergyRank`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeviceEnergyRankProps {
    /// The devices, most first.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each device's use in kWh.
    #[prop(default)]
    pub kwh: Prop<Vec<f64>>,
    /// Fill or cell bars.
    #[prop(default)]
    pub variant: Prop<DeviceEnergyRankVariant>,
}

/// The looks of [`DeviceEnergyRank`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeviceEnergyRankVariant {
    /// Fill bars.
    #[default]
    Fill,
    /// Cell bars.
    Cells,
}

/// the devices that used the most energy this month, each a bar scaled to the top one with its kWh.
#[component]
pub fn DeviceEnergyRank(props: DeviceEnergyRankProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let bars = dynamic(move || {
              let top = props.kwh.with(|k| k.iter().cloned().fold(0.0_f64, f64::max)).max(1.0);
              let look = match props.variant.get() { DeviceEnergyRankVariant::Fill => ProgressBarVariant::Fill, DeviceEnergyRankVariant::Cells => ProgressBarVariant::Cells };
              stack().variant(StackVariant::Column).children(props.names.get().into_iter().zip(props.kwh.get()).map(move |(n, k)| progress_bar().label(n).value(k / top * 100.0).format(SharedString::from(copy::DR_KWH().replace("{kwh}", &format!("{k:.0}")))).variant(look).size(Size::Small).into_element()).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::DR_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    bars
                )
        })
    })
}
