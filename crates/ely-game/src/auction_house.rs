//! 2162 AuctionHouse: the auction house: a search, the listings with quantity, current bid, buyout and time left, a bid to place on the chosen one, and a buyout key. (compose d6285785)

use ely_nsh_base::{ButtonVariant, DataTableVariant, NumberFieldVariant, NumberRange, Size, StackVariant, button, data_table, number_field, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AuctionHouse`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AuctionHouseProps {
    /// Each listing: item, quantity, bid, buyout, time left.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each listing's current bid.
    #[prop(default)]
    pub bids: Prop<Vec<f64>>,
    /// The coin held.
    #[prop(default)]
    pub coin: Prop<f64>,
    /// Striped or ledger rows.
    #[prop(default)]
    pub variant: Prop<AuctionHouseVariant>,
}

/// The looks of [`AuctionHouse`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AuctionHouseVariant {
    /// Striped.
    #[default]
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`AuctionHouse`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AuctionHouseEvent {
    /// A bid was placed on a listing.
    #[args(listing, bid)]
    Bid(u32, f64),
    /// A listing was bought out.
    #[args(listing)]
    Buyout(u32),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// the auction house: a search, the listings with quantity, current bid, buyout and time left, a bid to place on the chosen one, and a buyout key.
#[component]
pub fn AuctionHouse(props: AuctionHouseProps, cx: Scope<AuctionHouseEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(u32::MAX);
            let bid = signal(0.0f64);
            let floor = move || props.bids.with(|b| b.get(at.get() as usize).copied().unwrap_or(0.0)) + 1.0;
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::AH_SEARCH()).placeholder(copy::AH_HINT()).clear(copy::AH_CLEAR()).on_submit(move |v: &String| cx.emit(AuctionHouseEvent::Search(v.clone())))
                )
                .child(
                    data_table().label(copy::AH_TITLE()).columns(split(copy::AH_COLUMNS())).rows(props.rows).empty(copy::AH_EMPTY()).sort(copy::AH_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AuctionHouseVariant::Striped => DataTableVariant::Striped, AuctionHouseVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { at.set(*i); bid.set(floor()) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::AH_BID()).value(Prop::bind(move || bid.get())).range(Prop::bind(move || NumberRange::new(floor(), props.coin.get().max(floor()), 1.0))).variant(NumberFieldVariant::Spin).size(Size::Small)
                                .on_change(move |v: &f64| { bid.set(*v) })
                        )
                        .child(
                            button().label(copy::AH_PLACE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || at.get() == u32::MAX || bid.get() > props.coin.get()))
                                .on_press(move || cx.emit(AuctionHouseEvent::Bid(at.get_untracked(), bid.get_untracked())))
                        )
                        .child(
                            button().label(copy::AH_BUYOUT()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || at.get() == u32::MAX)).on_press(move || cx.emit(AuctionHouseEvent::Buyout(at.get_untracked())))
                        )
                )
        })
    })
}
