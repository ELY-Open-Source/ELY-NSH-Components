//! 2358 IntradayTrading: intraday trading: the order book for a contract, and an order to place with side, volume and price. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, DataTableVariant, HeadingVariant, NumberFieldVariant, NumberRange, SegmentedControlVariant, Size, StackVariant, button, data_table, heading, number_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IntradayTrading`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IntradayTradingProps {
    /// The contract traded.
    #[prop(default)]
    pub contract: Prop<SharedString>,
    /// The book: side, volume and price, best first.
    #[prop(default)]
    pub book: Prop<Vec<Vec<SharedString>>>,
    /// Outline or solid sides.
    #[prop(default)]
    pub variant: Prop<IntradayTradingVariant>,
}

/// The looks of [`IntradayTrading`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IntradayTradingVariant {
    /// Outline sides.
    #[default]
    Outline,
    /// Solid sides.
    Solid,
}

/// What a [`IntradayTrading`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IntradayTradingEvent {
    /// An order was placed.
    #[args(side, volume, price)]
    Order(u32, f64, f64),
}

/// intraday trading: the order book for a contract, and an order to place with side, volume and price.
#[component]
pub fn IntradayTrading(props: IntradayTradingProps, cx: Scope<IntradayTradingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let side = signal(0u32);
            let volume = signal(5.0f64);
            let price = signal(0.0f64);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.contract).variant(HeadingVariant::Title)
                )
                .child(
                    data_table().label(copy::ID_BOOK()).columns(split(copy::ID_COLUMNS())).rows(props.book).empty(copy::ID_EMPTY()).sort(copy::ID_SORT()).variant(DataTableVariant::Striped).size(Size::Small)
                )
                .child(
                    segmented_control().label(copy::ID_SIDE()).items(split(copy::ID_SIDES())).value(Prop::bind(move || side.get())).on_change(move |i: &u32| side.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { IntradayTradingVariant::Outline => SegmentedControlVariant::Outline, IntradayTradingVariant::Solid => SegmentedControlVariant::Solid }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::ID_VOLUME()).value(Prop::bind(move || volume.get())).range(NumberRange::new(0.1, 500.0, 0.1)).units(vec![SharedString::from(copy::ID_MW())]).variant(NumberFieldVariant::Unit).on_change(move |v: &f64| volume.set(*v))
                        )
                        .child(
                            number_field().label(copy::ID_PRICE()).value(Prop::bind(move || price.get())).range(NumberRange::new(-500.0, 4000.0, 0.01)).units(vec![SharedString::from(copy::ID_CURRENCY())]).variant(NumberFieldVariant::Currency).on_change(move |v: &f64| price.set(*v))
                        )
                )
                .child(
                    button().label(copy::ID_PLACE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(IntradayTradingEvent::Order(side.get_untracked(), volume.get_untracked(), price.get_untracked())))
                )
        })
    })
}
