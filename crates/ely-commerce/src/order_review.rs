//! 0638 OrderReview: the last look before paying: the lines as a table, where it ships and how it is paid each with an edit link, the total and a place-order key. (compose bb3b4726)

use ely_nsh_base::{CardVariant, DataTableVariant, LoadingButtonVariant, Size, StackVariant, card, data_table, loading_button, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderReview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderReviewProps {
    /// Each line: product, quantity, amount.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The shipping address lines.
    #[prop(default)]
    pub address: Prop<Vec<SharedString>>,
    /// The payment method lines.
    #[prop(default)]
    pub payment: Prop<Vec<SharedString>>,
    /// The total to pay.
    #[prop(default)]
    pub total: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// The order is being placed.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Outlined or striped table.
    #[prop(default)]
    pub variant: Prop<OrderReviewVariant>,
}

/// The looks of [`OrderReview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderReviewVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`OrderReview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderReviewEvent {
    /// Editing the address (0) or payment (1) was asked for.
    #[args(section)]
    Edit(u32),
    /// The order was placed.
    Place,
}

/// the last look before paying: the lines as a table, where it ships and how it is paid each with an edit link, the total and a place-order key.
#[component]
pub fn OrderReview(props: OrderReviewProps, cx: Scope<OrderReviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::OR_ITEMS()).columns(split(copy::OR_COLUMNS())).rows(props.rows).empty(copy::OR_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { OrderReviewVariant::Outline => DataTableVariant::Outline, OrderReviewVariant::Striped => DataTableVariant::Striped }))
                )
                .child(
                    card().title(copy::OR_SHIP()).body(Prop::bind(move || SharedString::from(props.address.get().join("\n")))).action(copy::OR_EDIT()).variant(CardVariant::Rail)
                        .on_action(move || cx.emit(OrderReviewEvent::Edit(0)))
                )
                .child(
                    card().title(copy::OR_PAY()).body(Prop::bind(move || SharedString::from(props.payment.get().join("\n")))).action(copy::OR_EDIT()).variant(CardVariant::Rail)
                        .on_action(move || cx.emit(OrderReviewEvent::Edit(1)))
                )
                .child(
                    number_display().label(copy::OR_TOTAL()).value(props.total).decimals(2).unit(props.currency).size(Size::Large)
                )
                .child(
                    loading_button().label(copy::OR_PLACE()).loading(props.loading).variant(LoadingButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(OrderReviewEvent::Place))
                )
        })
    })
}
