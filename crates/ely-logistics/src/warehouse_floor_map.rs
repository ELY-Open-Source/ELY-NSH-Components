//! 0722 WarehouseFloorMap: the warehouse floor as a heat grid of aisles by bays, each cell as full as its racks; a cell picked names its zone below. (compose ad5a89da)

use ely_nsh_base::{HeatmapVariant, MonoReadoutVariant, StackVariant, TextVariant, heatmap, mono_readout, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WarehouseFloorMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WarehouseFloorMapProps {
    /// The aisles, top to bottom.
    #[prop(default)]
    pub aisles: Prop<Vec<SharedString>>,
    /// The bays, left to right.
    #[prop(default)]
    pub bays: Prop<Vec<SharedString>>,
    /// Each aisle's bays, how full, 0 to 1.
    #[prop(default)]
    pub fill: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<WarehouseFloorMapVariant>,
}

/// The looks of [`WarehouseFloorMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WarehouseFloorMapVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`WarehouseFloorMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WarehouseFloorMapEvent {
    /// A cell was picked, aisle by aisle.
    #[args(cell)]
    Select(u32),
}

/// the warehouse floor as a heat grid of aisles by bays, each cell as full as its racks; a cell picked names its zone below.
#[component]
pub fn WarehouseFloorMap(props: WarehouseFloorMapProps, cx: Scope<WarehouseFloorMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(None::<u32>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let readout = dynamic(move || match picked.get() {
                Some(i) => {
                    let per = props.bays.with(|b| b.len()).max(1);
                    let (row, col) = (i as usize / per, i as usize % per);
                    let full = props.fill.with(|f| f.get(row).and_then(|r| r.get(col)).copied().unwrap_or_default());
                    mono_readout().label(SharedString::from(copy::WF_CELL().replace("{aisle}", &props.aisles.with(|a| a.get(row).cloned().unwrap_or_default())).replace("{bay}", &props.bays.with(|b| b.get(col).cloned().unwrap_or_default()))))
                        .value(SharedString::from(format!("{:.0}", full * 100.0))).unit(copy::WF_PERCENT()).variant(MonoReadoutVariant::Frame).into_element()
                }
                None => text().text(copy::WF_HINT()).variant(TextVariant::Muted).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    heatmap().label(copy::WF_MAP()).rows(props.aisles).columns(props.bays).values(props.fill).legend(split(copy::WF_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { WarehouseFloorMapVariant::Cells => HeatmapVariant::Cells, WarehouseFloorMapVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| { picked.set(Some(*i)); cx.emit(WarehouseFloorMapEvent::Select(*i)) })
                )
                .child(
                    readout
                )
        })
    })
}
