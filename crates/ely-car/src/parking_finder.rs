//! 1645 ParkingFinder: car parks near the destination in a table of distance, free spaces and price, filtered by kind. (compose eaaaed5c)

use ely_nsh_base::{DataTableVariant, PanelVariant, Size, data_table, panel, segmented_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParkingFinder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParkingFinderProps {
    /// Each car park: name, distance, spaces, price.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// How many car parks of each kind.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The kind shown.
    #[prop(default)]
    pub filter: Prop<u32>,
    /// An outline, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<ParkingFinderVariant>,
}

/// The looks of [`ParkingFinder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParkingFinderVariant {
    /// Outline.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// Ledger.
    Ledger,
}

/// What a [`ParkingFinder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParkingFinderEvent {
    /// Another kind was chosen.
    #[args(kind)]
    Filter(u32),
    /// A car park was picked.
    #[args(park)]
    Pick(u32),
}

/// car parks near the destination in a table of distance, free spaces and price, filtered by kind.
#[component]
pub fn ParkingFinder(props: ParkingFinderProps, cx: Scope<ParkingFinderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::PF_LABEL()).variant(PanelVariant::Inset)
                .child(
                    segmented_nav().label(copy::PF_FILTER()).items(split(copy::PF_KINDS())).counts(props.counts).current(props.filter).size(Size::Small).on_change(move |i: &u32| cx.emit(ParkingFinderEvent::Filter(*i)))
                )
                .child(
                    data_table().label(copy::PF_LABEL()).columns(split(copy::PF_COLUMNS())).rows(props.rows).empty(copy::PF_EMPTY()).sort(copy::PF_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { ParkingFinderVariant::Outline => DataTableVariant::Outline, ParkingFinderVariant::Striped => DataTableVariant::Striped, ParkingFinderVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(ParkingFinderEvent::Pick(*i)))
                )
        })
    })
}
