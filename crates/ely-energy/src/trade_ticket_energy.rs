//! 2370 TradeTicketEnergy: an energy trade ticket: the product, buy or sell, volume, price and delivery date, and a key to book the trade. (compose df1b3680)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, SelectItem, date_picker, form, number_field, radio_group, select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TradeTicketEnergy`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TradeTicketEnergyProps {
    /// The products to trade.
    #[prop(default)]
    pub products: Prop<Vec<SharedString>>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<TradeTicketEnergyVariant>,
}

/// The looks of [`TradeTicketEnergy`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TradeTicketEnergyVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`TradeTicketEnergy`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TradeTicketEnergyEvent {
    /// The trade was booked.
    #[args(product, side, volume, price, delivery)]
    Book(u32, u32, f64, f64, String),
}

/// an energy trade ticket: the product, buy or sell, volume, price and delivery date, and a key to book the trade.
#[component]
pub fn TradeTicketEnergy(props: TradeTicketEnergyProps, cx: Scope<TradeTicketEnergyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.products.with(|p| p.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let product = signal(None::<SharedString>);
            let side = signal(0u32);
            let volume = signal(10.0f64);
            let price = signal(0.0f64);
            let day = signal(SharedString::default());
            let problem = move || if product.get().is_none() { copy::TT_PICK() } else if day.get().is_empty() { copy::TT_DATE() } else { SharedString::default() };
            form().title(copy::TT_TITLE()).submit(copy::TT_BOOK())
                .invalid(Prop::bind(move || !problem().is_empty())).message(Prop::bind(move || SharedString::from(problem())))
                .variant(Prop::bind(move || match props.variant.get() { TradeTicketEnergyVariant::Sheet => FormVariant::Sheet, TradeTicketEnergyVariant::Bare => FormVariant::Bare }))
                .on_submit(move || if problem().is_empty() { cx.emit(TradeTicketEnergyEvent::Book(product.get().and_then(|p| p.parse().ok()).unwrap_or(0), side.get(), volume.get(), price.get(), day.get().to_string())) })
                .child(
                    select().label(copy::TT_PRODUCT()).items(Prop::bind(items)).value(Prop::bind(move || product.get())).placeholder(copy::TT_CHOOSE()).on_change(move |v: &String| product.set(Some(SharedString::from(v.clone()))))
                )
                .child(
                    radio_group().label(copy::TT_SIDE()).items(split(copy::TT_SIDES())).value(Prop::bind(move || side.get())).on_change(move |i: &u32| side.set(*i))
                )
                .child(
                    number_field().label(copy::TT_VOLUME()).value(Prop::bind(move || volume.get())).range(NumberRange::new(0.1, 1000.0, 0.1)).units(vec![SharedString::from(copy::TT_MW())]).variant(NumberFieldVariant::Unit).on_change(move |v: &f64| volume.set(*v))
                )
                .child(
                    number_field().label(copy::TT_PRICE()).value(Prop::bind(move || price.get())).range(NumberRange::new(-500.0, 4000.0, 0.01)).units(vec![SharedString::from(copy::TT_CURRENCY())]).variant(NumberFieldVariant::Currency).on_change(move |v: &f64| price.set(*v))
                )
                .child(
                    date_picker().label(copy::TT_DELIVERY()).value(Prop::bind(move || day.get())).keys(split(copy::TT_KEYS())).weekdays(split(copy::TT_WEEKDAYS())).months(split(copy::TT_MONTHS())).on_change(move |v: &String| day.set(SharedString::from(v.clone())))
                )
        })
    })
}
