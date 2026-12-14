//! 1651 ArrivalCard: you have arrived: the place, the address and walk from where the car stopped, and a key to find parking. (compose eaaaed5c)

use ely_nsh_base::{CardVariant, DescriptionListVariant, card, description_list};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArrivalCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArrivalCardProps {
    /// The place.
    #[prop(default)]
    pub place: Prop<SharedString>,
    /// The address, the walk and the arrival time.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<ArrivalCardVariant>,
}

/// The looks of [`ArrivalCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArrivalCardVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`ArrivalCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArrivalCardEvent {
    /// Find parking was pressed.
    Park,
}

/// you have arrived: the place, the address and walk from where the car stopped, and a key to find parking.
#[component]
pub fn ArrivalCard(props: ArrivalCardProps, cx: Scope<ArrivalCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.place).meta(copy::AR_ARRIVED()).action(copy::AR_PARK()).variant(CardVariant::Rail).on_action(move || cx.emit(ArrivalCardEvent::Park))
                .child(
                    description_list().title(copy::AR_DETAILS()).terms(split(copy::AR_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { ArrivalCardVariant::Rows => DescriptionListVariant::Rows, ArrivalCardVariant::Cells => DescriptionListVariant::Cells }))
                )
        })
    })
}
