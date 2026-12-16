//! 2445 BuildingInfo: a building's record: its photo, name and address, its key facts, and tabs for owners, inspections and permits. (compose 5fb7f096)

use ely_nsh_base::{CardVariant, DescriptionListVariant, ImageVariant, TabsVariant, card, description_list, image, tabs};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BuildingInfo`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BuildingInfoProps {
    /// The building.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its address.
    #[prop(default)]
    pub address: Prop<SharedString>,
    /// Its photo.
    #[prop(default)]
    pub photo: Prop<SharedString>,
    /// Floors, height, built and use.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// The owners, inspections and permits text.
    #[prop(default)]
    pub records: Prop<Vec<SharedString>>,
    /// An outline or ink card.
    #[prop(default)]
    pub variant: Prop<BuildingInfoVariant>,
}

/// The looks of [`BuildingInfo`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BuildingInfoVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// What a [`BuildingInfo`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BuildingInfoEvent {
    /// A tab was opened.
    #[args(tab)]
    Tab(u32),
}

/// a building's record: its photo, name and address, its key facts, and tabs for owners, inspections and permits.
#[component]
pub fn BuildingInfo(props: BuildingInfoProps, cx: Scope<BuildingInfoEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.name).meta(props.address)
                .variant(Prop::bind(move || match props.variant.get() { BuildingInfoVariant::Outline => CardVariant::Outline, BuildingInfoVariant::Ink => CardVariant::Ink }))
                .child(
                    image().src(props.photo).alt(copy::BI_PHOTO()).fallback(copy::BI_NO_PHOTO()).ratio(1.6).variant(ImageVariant::Plate)
                )
                .child(
                    description_list().title(copy::BI_FACTS()).terms(split(copy::BI_TERMS())).details(props.facts).variant(DescriptionListVariant::Cells)
                )
                .child(
                    tabs().label(copy::BI_RECORDS()).tabs(split(copy::BI_TABS())).panels(props.records).current(0).variant(TabsVariant::Folder)
                        .on_change(move |i: &u32| cx.emit(BuildingInfoEvent::Tab(*i)))
                )
        })
    })
}
