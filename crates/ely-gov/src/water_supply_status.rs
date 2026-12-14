//! 2508 WaterSupplyStatus: the water supply: the reservoir level on a lamp bar, each area's supply state and pressure, and planned interruptions with their dates. (compose 13cd6e1b)

use ely_nsh_base::{LedBarVariant, Size, StackVariant, data_table, led_bar, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaterSupplyStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WaterSupplyStatusProps {
    /// The reservoir level, 0 to 1.
    #[prop(default)]
    pub reservoir: Prop<f64>,
    /// Each area: name, state, pressure.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Planned interruptions.
    #[prop(default)]
    pub planned: Prop<Vec<SharedString>>,
    /// When each interruption is.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<WaterSupplyStatusVariant>,
}

/// The looks of [`WaterSupplyStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaterSupplyStatusVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// the water supply: the reservoir level on a lamp bar, each area's supply state and pressure, and planned interruptions with their dates.
#[component]
pub fn WaterSupplyStatus(props: WaterSupplyStatusProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_bar().label(copy::WS_RESERVOIR()).value(Prop::bind(move || props.reservoir.get() as f32)).readout(copy::WS_READOUT()).segments(20)
                        .variant(Prop::bind(move || match props.variant.get() { WaterSupplyStatusVariant::Block => LedBarVariant::Block, WaterSupplyStatusVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    data_table().label(copy::WS_AREAS()).columns(split(copy::WS_COLUMNS())).rows(props.rows).empty(copy::WS_NONE()).sort(copy::WS_SORT()).size(Size::Small)
                )
                .child(
                    list().label(copy::WS_PLANNED()).items(props.planned).descriptions(props.dates).empty(copy::WS_NO_WORKS()).size(Size::Small)
                )
        })
    })
}
