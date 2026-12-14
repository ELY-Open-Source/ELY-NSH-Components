//! 1020 LibraryLoan: a reader's library account: the card's barcode, the books out with due dates and renewals used, fines owed, and keys to renew one book or all of them. (compose 0ca0a536)

use ely_nsh_base::{BarcodeVariant, ButtonVariant, DataTableVariant, Size, StackVariant, barcode, button, data_table, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LibraryLoan`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LibraryLoanProps {
    /// The library card number.
    #[prop(default)]
    pub card: Prop<SharedString>,
    /// Each book: title, due, renewals used.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Fines owed.
    #[prop(default)]
    pub fines: Prop<SharedString>,
    /// Ink or plate barcode.
    #[prop(default)]
    pub variant: Prop<LibraryLoanVariant>,
}

/// The looks of [`LibraryLoan`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LibraryLoanVariant {
    /// Ink.
    #[default]
    Ink,
    /// A plate.
    Plate,
}

/// What a [`LibraryLoan`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LibraryLoanEvent {
    /// Renewing a book was asked for.
    #[args(book)]
    Renew(u32),
    /// Renewing every book was asked for.
    RenewAll,
}

/// a reader's library account: the card's barcode, the books out with due dates and renewals used, fines owed, and keys to renew one book or all of them.
#[component]
pub fn LibraryLoan(props: LibraryLoanProps, cx: Scope<LibraryLoanEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(None::<u32>);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            barcode().value(props.card).label(copy::LL_CARD()).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { LibraryLoanVariant::Ink => BarcodeVariant::Ink, LibraryLoanVariant::Plate => BarcodeVariant::Plate }))
                        )
                        .child(
                            number_display().label(copy::LL_FINES()).value(Prop::bind(move || props.fines.get().trim_start_matches(|c: char| !c.is_ascii_digit()).parse().unwrap_or(0.0))).decimals(2).unit(copy::LL_CURRENCY()).size(Size::Small)
                        )
                )
                .child(
                    data_table().label(copy::LL_LABEL()).columns(split(copy::LL_COLUMNS())).rows(props.rows).empty(copy::LL_EMPTY()).sort(copy::LL_SORT()).variant(DataTableVariant::Striped).size(Size::Small)
                        .on_select(move |i: &u32| at.set(Some(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::LL_RENEW()).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || at.get().is_none())).on_press(move || { if let Some(i) = at.get() { cx.emit(LibraryLoanEvent::Renew(i)) } })
                        )
                        .child(
                            button().label(copy::LL_RENEW_ALL()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || props.rows.with(|r| r.is_empty()))).on_press(move || cx.emit(LibraryLoanEvent::RenewAll))
                        )
                )
        })
    })
}
