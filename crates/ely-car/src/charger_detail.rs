//! 1696 ChargerDetail: one charging site: its name and address, how drivers rate it, its connectors with power and state, and a key to go there. (compose eaaaed5c)

use ely_nsh_base::{CardVariant, Size, card, data_table, rating};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargerDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargerDetailProps {
    /// The site.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its address.
    #[prop(default)]
    pub address: Prop<SharedString>,
    /// Its rating, 1 to 5.
    #[prop(default)]
    pub rating: Prop<u32>,
    /// Each connector: type, power, state.
    #[prop(default)]
    pub connectors: Prop<Vec<Vec<SharedString>>>,
    /// Outline, ink or rail card.
    #[prop(default)]
    pub variant: Prop<ChargerDetailVariant>,
}

/// The looks of [`ChargerDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargerDetailVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
    /// A rail card.
    Rail,
}

/// What a [`ChargerDetail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChargerDetailEvent {
    /// Go here was pressed.
    Go,
}

/// one charging site: its name and address, how drivers rate it, its connectors with power and state, and a key to go there.
#[component]
pub fn ChargerDetail(props: ChargerDetailProps, cx: Scope<ChargerDetailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.name).body(props.address).action(copy::CD_GO())
                .variant(Prop::bind(move || match props.variant.get() { ChargerDetailVariant::Outline => CardVariant::Outline, ChargerDetailVariant::Ink => CardVariant::Ink, ChargerDetailVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(ChargerDetailEvent::Go))
                .child(
                    rating().label(copy::CD_RATING()).value(props.rating).total(5).step(copy::CD_STEP()).format(copy::CD_OF()).disabled(true).size(Size::Small)
                )
                .child(
                    data_table().label(copy::CD_CONNECTORS()).columns(split(copy::CD_COLUMNS())).rows(props.connectors).empty(copy::CD_EMPTY()).sort(copy::CD_SORT()).size(Size::Small)
                )
        })
    })
}
