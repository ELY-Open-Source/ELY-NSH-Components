//! 2348 AncillaryServices: grid services: revenue from services this month, and each service to enrol in with its capacity and price. (compose df1b3680)

use ely_nsh_base::{CheckboxGroupVariant, StackVariant, StatCardVariant, checkbox_group, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AncillaryServices`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AncillaryServicesProps {
    /// Revenue this month.
    #[prop(default)]
    pub revenue: Prop<SharedString>,
    /// Each service.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// Each service's capacity and price.
    #[prop(default)]
    pub offers: Prop<Vec<SharedString>>,
    /// The services enrolled in.
    #[prop(default)]
    pub enrolled: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<AncillaryServicesVariant>,
}

/// The looks of [`AncillaryServices`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AncillaryServicesVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`AncillaryServices`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AncillaryServicesEvent {
    /// Enrolment changed.
    #[args(services)]
    Enrol(Vec<String>),
}

/// grid services: revenue from services this month, and each service to enrol in with its capacity and price.
#[component]
pub fn AncillaryServices(props: AncillaryServicesProps, cx: Scope<AncillaryServicesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::AN_REVENUE()).value(props.revenue).up(copy::AN_UP()).down(copy::AN_DOWN()).period(copy::AN_PERIOD()).variant(StatCardVariant::Plate)
                )
                .child(
                    checkbox_group().label(copy::AN_SERVICES()).items(props.services).hints(props.offers).value(props.enrolled)
                        .variant(Prop::bind(move || match props.variant.get() { AncillaryServicesVariant::List => CheckboxGroupVariant::List, AncillaryServicesVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| cx.emit(AncillaryServicesEvent::Enrol(v.clone())))
                )
        })
    })
}
