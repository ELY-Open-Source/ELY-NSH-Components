//! 0548 ReceiptPrintPreview: a till receipt as it will print: the shop's stamp, the items and total in a bracketed frame, a dotted tear line and the barcode, then print. (compose 4b766c6f)

use ely_nsh_base::{BarcodeVariant, ButtonVariant, DataTableVariant, DividerVariant, FrameVariant, LogoVariant, MonoReadoutVariant, Size, StackVariant, barcode, button, data_table, divider, frame, logo, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReceiptPrintPreview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReceiptPrintPreviewProps {
    /// The shop's name.
    #[prop(default)]
    pub shop: Prop<SharedString>,
    /// Item, quantity and price per line.
    #[prop(default)]
    pub items: Prop<Vec<Vec<SharedString>>>,
    /// The total with its currency, as the caller writes it.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// The receipt number, printed as a barcode.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Bracketed or ruled frame.
    #[prop(default)]
    pub variant: Prop<ReceiptPrintPreviewVariant>,
}

/// The looks of [`ReceiptPrintPreview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReceiptPrintPreviewVariant {
    /// A bracketed frame.
    #[default]
    Bracket,
    /// A ruled frame.
    Ruler,
}

/// What a [`ReceiptPrintPreview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReceiptPrintPreviewEvent {
    /// Printing was asked for.
    Print,
}

/// a till receipt as it will print: the shop's stamp, the items and total in a bracketed frame, a dotted tear line and the barcode, then print.
#[component]
pub fn ReceiptPrintPreview(props: ReceiptPrintPreviewProps, cx: Scope<ReceiptPrintPreviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    frame().tag(copy::PR_TAG())
                        .variant(Prop::bind(move || match props.variant.get() { ReceiptPrintPreviewVariant::Bracket => FrameVariant::Bracket, ReceiptPrintPreviewVariant::Ruler => FrameVariant::Ruler }))
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    logo().mark(props.shop).label(props.shop).variant(LogoVariant::Stamp).size(Size::Small)
                                )
                                .child(
                                    data_table().label(copy::PR_ITEMS()).columns(split(copy::PR_COLUMNS())).rows(props.items).empty(copy::PR_EMPTY()).variant(DataTableVariant::Ledger).size(Size::Small)
                                )
                                .child(
                                    divider().label(copy::PR_TEAR()).variant(DividerVariant::Dotted)
                                )
                                .child(
                                    mono_readout().label(copy::PR_TOTAL()).value(props.total).places(12).variant(MonoReadoutVariant::Frame)
                                )
                                .child(
                                    barcode().value(props.code).label(copy::PR_CODE()).variant(BarcodeVariant::Ink).size(Size::Small)
                                )
                        )
                )
                .child(
                    button().label(copy::PR_PRINT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ReceiptPrintPreviewEvent::Print))
                )
        })
    })
}
