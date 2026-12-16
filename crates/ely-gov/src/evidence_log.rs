//! 2494 EvidenceLog: the evidence log: every item with its tag, where it was found and who holds it, the chosen item's tag as a barcode, and a key to hand it on. (compose 5fb7f096)

use ely_nsh_base::{BarcodeVariant, ButtonVariant, DataTableVariant, Size, StackVariant, barcode, button, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EvidenceLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EvidenceLogProps {
    /// Each item: tag, item, found, held by.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// An ink or plate barcode.
    #[prop(default)]
    pub variant: Prop<EvidenceLogVariant>,
}

/// The looks of [`EvidenceLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EvidenceLogVariant {
    /// An ink barcode.
    #[default]
    Ink,
    /// A plate barcode.
    Plate,
}

/// What a [`EvidenceLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EvidenceLogEvent {
    /// Handing on was asked for.
    #[args(item)]
    Transfer(u32),
}

/// the evidence log: every item with its tag, where it was found and who holds it, the chosen item's tag as a barcode, and a key to hand it on.
#[component]
pub fn EvidenceLog(props: EvidenceLogProps, cx: Scope<EvidenceLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let tag = move || props.rows.with(|r| r.get(at.get() as usize).and_then(|x| x.first().cloned()).unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::EV_TABLE()).columns(split(copy::EV_COLUMNS())).rows(props.rows).empty(copy::EV_NONE()).sort(copy::EV_SORT()).variant(DataTableVariant::Ledger)
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            barcode().value(Prop::bind(tag)).label(copy::EV_CODE()).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { EvidenceLogVariant::Ink => BarcodeVariant::Ink, EvidenceLogVariant::Plate => BarcodeVariant::Plate }))
                        )
                        .child(
                            button().label(copy::EV_TRANSFER()).variant(ButtonVariant::Outline).on_press(move || cx.emit(EvidenceLogEvent::Transfer(at.get())))
                        )
                )
        })
    })
}
