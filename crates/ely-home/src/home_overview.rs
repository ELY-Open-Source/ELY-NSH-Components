//! 1520 HomeOverview: the home at a glance: its name, the readings that matter, and a card for each room to open. (compose 7fde77d6)

use ely_nsh_base::{CardGridVariant, HeadingVariant, KpiStripVariant, StackVariant, card_grid, heading, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HomeOverview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HomeOverviewProps {
    /// The home's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The inside temperature, humidity, lights on and power now, as shown.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The rooms.
    #[prop(default)]
    pub rooms: Prop<Vec<SharedString>>,
    /// A line under each room.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// A strip or ink readings.
    #[prop(default)]
    pub variant: Prop<HomeOverviewVariant>,
}

/// The looks of [`HomeOverview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HomeOverviewVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// What a [`HomeOverview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HomeOverviewEvent {
    /// A room was opened.
    #[args(index)]
    Room(u32),
}

/// the home at a glance: its name, the readings that matter, and a card for each room to open.
#[component]
pub fn HomeOverview(props: HomeOverviewProps, cx: Scope<HomeOverviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.name).variant(HeadingVariant::Title)
                )
                .child(
                    kpi_strip().label(copy::HV_READINGS()).items(split(copy::HV_ITEMS())).values(props.values)
                        .variant(Prop::bind(move || match props.variant.get() { HomeOverviewVariant::Strip => KpiStripVariant::Strip, HomeOverviewVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    card_grid().label(copy::HV_ROOMS()).titles(props.rooms).meta(props.details).variant(CardGridVariant::Grid).on_select(move |i: &u32| cx.emit(HomeOverviewEvent::Room(*i)))
                )
        })
    })
}
