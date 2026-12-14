//! 2126 ShopKeeper: a trader: buy or sell, the goods with their price and stock, the coin held, how many to deal, and the deal key held back when the coin falls short. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, DataTableVariant, HeadingVariant, NumberDisplayVariant, NumberFieldVariant, NumberRange, Size, StackVariant, button, caption, data_table, heading, number_display, number_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShopKeeper`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShopKeeperProps {
    /// The trader.
    #[prop(default)]
    pub trader: Prop<SharedString>,
    /// Each good: name, price, stock.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each good's price.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// The coin held.
    #[prop(default)]
    pub coin: Prop<f64>,
    /// Striped or ledger rows.
    #[prop(default)]
    pub variant: Prop<ShopKeeperVariant>,
}

/// The looks of [`ShopKeeper`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShopKeeperVariant {
    /// Striped.
    #[default]
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`ShopKeeper`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShopKeeperEvent {
    /// A deal: buy 0 or sell 1, the good, and how many.
    #[args(side, good, count)]
    Deal(u32, u32, u32),
}

/// a trader: buy or sell, the goods with their price and stock, the coin held, how many to deal, and the deal key held back when the coin falls short.
#[component]
pub fn ShopKeeper(props: ShopKeeperProps, cx: Scope<ShopKeeperEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mode = signal(0u32);
            let pick = signal(u32::MAX);
            let qty = signal(1.0f64);
            let cost = move || props.prices.with(|p| p.get(pick.get() as usize).copied().unwrap_or(0.0)) * qty.get();
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.trader).variant(HeadingVariant::Section)
                        )
                        .child(
                            number_display().label(copy::SO_COIN()).value(props.coin).decimals(0u32).variant(NumberDisplayVariant::Plain)
                        )
                )
                .child(
                    segmented_control().label(copy::SO_MODE()).items(split(copy::SO_MODES())).value(Prop::bind(move || mode.get())).on_change(move |i: &u32| mode.set(*i))
                )
                .child(
                    data_table().label(copy::SO_GOODS()).columns(split(copy::SO_COLUMNS())).rows(props.rows).empty(copy::SO_EMPTY()).sort(copy::SO_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ShopKeeperVariant::Striped => DataTableVariant::Striped, ShopKeeperVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| pick.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::SO_QTY()).value(Prop::bind(move || qty.get())).range(NumberRange::new(1.0, 99.0, 1.0)).variant(NumberFieldVariant::Stepper).size(Size::Small)
                                .on_change(move |v: &f64| { qty.set(*v) })
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::SO_COST().replace("{n}", &format!("{:.0}", cost()))))).variant(CaptionVariant::Note)
                        )
                        .child(
                            button().label(copy::SO_DEAL()).variant(ButtonVariant::Primary)
                                .disabled(Prop::bind(move || pick.get() == u32::MAX || (mode.get() == 0 && cost() > props.coin.get())))
                                .on_press(move || cx.emit(ShopKeeperEvent::Deal(mode.get_untracked(), pick.get_untracked(), qty.get_untracked() as u32)))
                        )
                )
        })
    })
}
