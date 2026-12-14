//! 0380 OrderTicket: an order in one sheet: side, type, quantity, limit price and time in force, the estimated cost against buying power before it is sent. (compose b5d59089)

use ely_nsh_base::{DescriptionListVariant, FormVariant, NumberFieldVariant, NumberRange, SegmentedControlVariant, SelectItem, Size, description_list, form, number_field, segmented_control, select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderTicket`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderTicketProps {
    /// The instrument.
    #[prop(default)]
    pub symbol: Prop<SharedString>,
    /// The last price; the limit starts here.
    #[prop(default)]
    pub price: Prop<f64>,
    /// Buying power.
    #[prop(default)]
    pub power: Prop<f64>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<OrderTicketVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`OrderTicket`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderTicketVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`OrderTicket`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderTicketEvent {
    /// The order was sent: side and type index, quantity and limit.
    #[args(side, kind, qty, limit)]
    Submit(u32, u32, f64, f64),
}

/// an order in one sheet: side, type, quantity, limit price and time in force, the estimated cost against buying power before it is sent.
#[component]
pub fn OrderTicket(props: OrderTicketProps, cx: Scope<OrderTicketEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let side = signal(0u32);
            let kind = signal(0u32);
            let qty = signal(1.0f64);
            let limit = signal(0.0f64);
            effect(move || limit.set(props.price.get()));
            let tif = signal(Some(SharedString::from(copy::OT_DAY())));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tifs = [copy::OT_DAY(), copy::OT_GTC(), copy::OT_IOC()].map(|t| SelectItem::new(t.clone(), t)).to_vec();
            let cost = move || qty.get() * if kind.get() == 0 { props.price.get() } else { limit.get() };
            let terms = split(copy::OT_TERMS());
            form().title(props.symbol).submit(Prop::bind(move || SharedString::from(if side.get() == 0 { copy::OT_SEND_BUY() } else { copy::OT_SEND_SELL() })))
                .invalid(Prop::bind(move || cost() > props.power.get())).message(Prop::bind(move || SharedString::from(if cost() > props.power.get() { copy::OT_SHORT() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { OrderTicketVariant::Sheet => FormVariant::Sheet, OrderTicketVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(OrderTicketEvent::Submit(side.get(), kind.get(), qty.get(), limit.get())))
                .child(
                    segmented_control().label(copy::OT_SIDE()).items(split(copy::OT_SIDES())).value(Prop::bind(move || side.get())).variant(SegmentedControlVariant::Solid).size(props.size)
                        .on_change(move |i: &u32| side.set(*i))
                )
                .child(
                    segmented_control().label(copy::OT_TYPE()).items(split(copy::OT_TYPES())).value(Prop::bind(move || kind.get())).size(props.size)
                        .on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    number_field().label(copy::OT_QTY()).value(Prop::bind(move || qty.get())).range(NumberRange::new(1.0, 1e6, 1.0)).variant(NumberFieldVariant::Stepper).size(props.size)
                        .on_change(move |v: &f64| qty.set(*v))
                )
                .child(
                    number_field().label(copy::OT_LIMIT()).value(Prop::bind(move || limit.get())).range(NumberRange::new(0.0, 1e7, 0.01)).variant(NumberFieldVariant::Currency).size(props.size)
                        .disabled(Prop::bind(move || kind.get() == 0)).on_change(move |v: &f64| limit.set(*v))
                )
                .child(
                    select().label(copy::OT_TIF()).items(tifs).value(Prop::bind(move || tif.get())).size(props.size)
                        .on_change(move |t: &String| tif.set(Some(t.clone().into())))
                )
                .child(
                    description_list().title(copy::OT_SUMMARY()).terms(terms).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || vec![format!("{:.2}", cost()).into(), format!("{:.2}", props.power.get()).into()]))
                )
        })
    })
}
