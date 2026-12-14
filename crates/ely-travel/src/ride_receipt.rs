//! 1743 RideReceipt: the ride's receipt: the route from and to, each line of the charge in a table, the total, and a key to download it. (compose f117ead0)

use ely_nsh_base::{DataTableVariant, DescriptionListVariant, DividerVariant, IconButtonVariant, IconGlyph, MonoReadoutVariant, StackVariant, data_table, description_list, divider, icon_button, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RideReceipt`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RideReceiptProps {
    /// From, to and the date, as shown.
    #[prop(default)]
    pub route: Prop<Vec<SharedString>>,
    /// Each charge: item and amount.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The total, as shown.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<RideReceiptVariant>,
}

/// The looks of [`RideReceipt`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RideReceiptVariant {
    /// Ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`RideReceipt`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RideReceiptEvent {
    /// Download was pressed.
    Download,
}

/// the ride's receipt: the route from and to, each line of the charge in a table, the total, and a key to download it.
#[component]
pub fn RideReceipt(props: RideReceiptProps, cx: Scope<RideReceiptEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::RC_TITLE()).terms(split(copy::RC_TERMS())).details(props.route).variant(DescriptionListVariant::Cells)
                )
                .child(
                    data_table().label(copy::RC_CHARGES()).columns(split(copy::RC_COLUMNS())).rows(props.rows).empty(copy::RC_EMPTY()).sort(copy::RC_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { RideReceiptVariant::Ledger => DataTableVariant::Ledger, RideReceiptVariant::Striped => DataTableVariant::Striped }))
                )
                .child(
                    divider().variant(DividerVariant::Heavy)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::RC_TOTAL()).value(props.total).places(9u32).variant(MonoReadoutVariant::Frame)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Download).label(copy::RC_DOWNLOAD()).variant(IconButtonVariant::Outline).on_press(move || cx.emit(RideReceiptEvent::Download))
                        )
                )
        })
    })
}
