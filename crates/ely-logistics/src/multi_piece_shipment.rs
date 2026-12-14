//! 0713 MultiPieceShipment: one shipment in several pieces: how many have arrived on a ring, and each piece in a table of number, weight and status that opens it. (compose ad5a89da)

use ely_nsh_base::{DataTableVariant, ProgressRingVariant, Size, StackVariant, data_table, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MultiPieceShipment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MultiPieceShipmentProps {
    /// Each piece: number, weight, status.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// How many pieces have arrived.
    #[prop(default)]
    pub delivered: Prop<u32>,
    /// Tick or segment ring.
    #[prop(default)]
    pub variant: Prop<MultiPieceShipmentVariant>,
}

/// The looks of [`MultiPieceShipment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MultiPieceShipmentVariant {
    /// A tick ring.
    #[default]
    Ticks,
    /// A segment ring.
    Segments,
}

/// What a [`MultiPieceShipment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MultiPieceShipmentEvent {
    /// A piece was opened.
    #[args(index)]
    Open(u32),
}

/// one shipment in several pieces: how many have arrived on a ring, and each piece in a table of number, weight and status that opens it.
#[component]
pub fn MultiPieceShipment(props: MultiPieceShipmentProps, cx: Scope<MultiPieceShipmentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let total = move || props.rows.with(|r| r.len()).max(1) as f64;
            stack().variant(StackVariant::Fold)
                .child(
                    progress_ring().label(copy::MP_ARRIVED()).value(Prop::bind(move || props.delivered.get() as f64 / total() * 100.0)).format(copy::MP_FORMAT()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { MultiPieceShipmentVariant::Ticks => ProgressRingVariant::Ticks, MultiPieceShipmentVariant::Segments => ProgressRingVariant::Segments }))
                )
                .child(
                    data_table().label(copy::MP_PIECES()).columns(split(copy::MP_COLUMNS())).rows(props.rows).empty(copy::MP_EMPTY()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(MultiPieceShipmentEvent::Open(*i)))
                )
        })
    })
}
