//! 0692 PackingSlip: the slip that goes in the box: the shop's stamp, the order's facts, the lines to pack as a table, the order number as bars, and a print key. (compose bb3b4726)

use ely_nsh_base::{BarcodeVariant, ButtonVariant, DataTableVariant, DescriptionListVariant, LogoVariant, PanelVariant, Size, barcode, button, data_table, description_list, logo, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PackingSlip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PackingSlipProps {
    /// The shop's name.
    #[prop(default)]
    pub store: Prop<SharedString>,
    /// The order number.
    #[prop(default)]
    pub order: Prop<SharedString>,
    /// Placed, ship to and method.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Each line: SKU, product, quantity.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Ink or plate bars.
    #[prop(default)]
    pub variant: Prop<PackingSlipVariant>,
}

/// The looks of [`PackingSlip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PackingSlipVariant {
    /// Ink bars.
    #[default]
    Ink,
    /// Bars on a plate.
    Plate,
}

/// What a [`PackingSlip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PackingSlipEvent {
    /// Printing was asked for.
    Print,
}

/// the slip that goes in the box: the shop's stamp, the order's facts, the lines to pack as a table, the order number as bars, and a print key.
#[component]
pub fn PackingSlip(props: PackingSlipProps, cx: Scope<PackingSlipEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::PS_TITLE()).meta(props.order).variant(PanelVariant::Inset)
                .child(
                    logo().mark(props.store).label(props.store).variant(LogoVariant::Stamp).size(Size::Small)
                )
                .child(
                    description_list().title(copy::PS_ORDER()).terms(split(copy::PS_TERMS())).details(props.details).variant(DescriptionListVariant::Cells)
                )
                .child(
                    data_table().label(copy::PS_LINES()).columns(split(copy::PS_COLUMNS())).rows(props.rows).empty(copy::PS_EMPTY()).variant(DataTableVariant::Ledger).size(Size::Small)
                )
                .child(
                    barcode().value(props.order).label(copy::PS_BARS())
                        .variant(Prop::bind(move || match props.variant.get() { PackingSlipVariant::Ink => BarcodeVariant::Ink, PackingSlipVariant::Plate => BarcodeVariant::Plate }))
                )
                .child(
                    button().label(copy::PS_PRINT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(PackingSlipEvent::Print))
                )
        })
    })
}
