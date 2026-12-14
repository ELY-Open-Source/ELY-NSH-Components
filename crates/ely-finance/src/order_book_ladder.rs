//! 0365 OrderBookLadder: bids and asks on a price ladder around the spread, the book's imbalance on an LED bar; a press picks a price. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, data_table, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderBookLadder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderBookLadderProps {
    /// Price and size per bid level, best first.
    #[prop(default)]
    pub bids: Prop<Vec<Vec<f64>>>,
    /// Price and size per ask level, best first.
    #[prop(default)]
    pub asks: Prop<Vec<Vec<f64>>>,
    /// Price decimals.
    #[prop(default)]
    pub decimals: Prop<u32>,
    /// Ledger or outline rows.
    #[prop(default)]
    pub variant: Prop<OrderBookLadderVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`OrderBookLadder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderBookLadderVariant {
    /// Ruled ledger rows.
    #[default]
    Ledger,
    /// Outlined rows.
    Outline,
}

/// What a [`OrderBookLadder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderBookLadderEvent {
    /// A level was picked.
    #[args(price)]
    Price(f64),
}

/// bids and asks on a price ladder around the spread, the book's imbalance on an LED bar; a press picks a price.
#[component]
pub fn OrderBookLadder(props: OrderBookLadderProps, cx: Scope<OrderBookLadderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let columns: Vec<SharedString> = [copy::OB_BID_SIZE(), copy::OB_BID(), copy::OB_ASK(), copy::OB_ASK_SIZE()].map(SharedString::from).to_vec();
            let level = move |side: &Vec<Vec<f64>>, i: usize| side.get(i).map(|l| (l.first().copied().unwrap_or_default(), l.get(1).copied().unwrap_or_default()));
            let rows = move || {
                let d = props.decimals.get() as usize;
                let (bids, asks) = (props.bids.get(), props.asks.get());
                (0..bids.len().max(asks.len())).map(|i| {
                    let cell = |l: Option<(f64, f64)>, price: bool| l.map(|(p, s)| if price { format!("{p:.d$}") } else { format!("{s}") }).unwrap_or_default().into();
                    vec![cell(level(&bids, i), false), cell(level(&bids, i), true), cell(level(&asks, i), true), cell(level(&asks, i), false)]
                }).collect::<Vec<Vec<SharedString>>>()
            };
            let depth = move |side: Vec<Vec<f64>>| side.iter().map(|l| l.get(1).copied().unwrap_or_default()).sum::<f64>();
            let imbalance = move || { let (b, a) = (depth(props.bids.get()), depth(props.asks.get())); if b + a > 0.0 { (b / (b + a)) as f32 } else { 0.5 } };
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    data_table().label(copy::OB_TITLE()).columns(columns).rows(Prop::bind(rows)).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { OrderBookLadderVariant::Ledger => DataTableVariant::Ledger, OrderBookLadderVariant::Outline => DataTableVariant::Outline }))
                        .on_select(move |i: &u32| {
                        let price = level(&props.bids.get_untracked(), *i as usize).or_else(|| level(&props.asks.get_untracked(), *i as usize)).map(|l| l.0).unwrap_or_default();
                        cx.emit(OrderBookLadderEvent::Price(price));
                        })
                )
                .child(
                    led_bar().label(copy::OB_IMBALANCE()).value(Prop::bind(imbalance)).readout(copy::OB_READOUT()).size(props.size)
                )
        })
    })
}
