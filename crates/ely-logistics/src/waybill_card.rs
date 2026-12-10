//! 0704 WaybillCard: one waybill: its number as bars, the carrier, where it goes from and to on what service, its status lamp and a key to track it. (compose d235be1c)

use ely_base::{BadgeVariant, BarcodeVariant, CardVariant, DescriptionListVariant, badge, barcode, card, description_list};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WaybillCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WaybillCardProps {
    /// The waybill number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// The carrier.
    #[prop(default)]
    pub carrier: Prop<SharedString>,
    /// From, to and service.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Where it stands, upper case.
    #[prop(default)]
    pub status: Prop<SharedString>,
    /// Ink or plate bars.
    #[prop(default)]
    pub variant: Prop<WaybillCardVariant>,
}

/// The looks of [`WaybillCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WaybillCardVariant {
    /// Ink bars.
    #[default]
    Ink,
    /// Bars on a plate.
    Plate,
}

/// What a [`WaybillCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WaybillCardEvent {
    /// Tracking was asked for.
    Track,
}

/// one waybill: its number as bars, the carrier, where it goes from and to on what service, its status lamp and a key to track it.
#[component]
pub fn WaybillCard(props: WaybillCardProps, cx: Scope<WaybillCardEvent>) -> impl IntoElement {
    let split = |s: &'static str| s.split(" | ").map(SharedString::from).collect::<Vec<_>>();
    card().title(props.number).meta(props.carrier).action(copy::WB_TRACK).variant(CardVariant::Outline).on_action(move || cx.emit(WaybillCardEvent::Track))
        .child(
            barcode().value(props.number).label(copy::WB_BARS)
                .variant(Prop::bind(move || match props.variant.get() { WaybillCardVariant::Ink => BarcodeVariant::Ink, WaybillCardVariant::Plate => BarcodeVariant::Plate }))
        )
        .child(
            description_list().title(copy::WB_ROUTE).terms(split(copy::WB_TERMS)).details(props.details).variant(DescriptionListVariant::Rows)
        )
        .child(
            badge().label(props.status).announce(Prop::bind(move || SharedString::from(copy::WB_STATUS.replace("{status}", &props.status.get())))).variant(BadgeVariant::Live)
        )
}
