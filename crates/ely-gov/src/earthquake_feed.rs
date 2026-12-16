//! 2459 EarthquakeFeed: earthquake alerts: the latest quake as a notice with its magnitude and place, and all recent quakes with depth and time in a table. (compose 5fb7f096)

use ely_nsh_base::{DataTableVariant, NotificationVariant, Size, StackVariant, data_table, notification, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EarthquakeFeed`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EarthquakeFeedProps {
    /// Where each quake was, newest first.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Each quake's magnitude.
    #[prop(default)]
    pub magnitudes: Prop<Vec<f64>>,
    /// Each quake's depth, in km.
    #[prop(default)]
    pub depths: Prop<Vec<f64>>,
    /// When each quake was.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A card or a row notice.
    #[prop(default)]
    pub variant: Prop<EarthquakeFeedVariant>,
}

/// The looks of [`EarthquakeFeed`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EarthquakeFeedVariant {
    /// A card notice.
    #[default]
    Card,
    /// A row notice.
    Row,
}

/// What a [`EarthquakeFeed`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EarthquakeFeedEvent {
    /// A quake was opened.
    #[args(quake)]
    Open(u32),
    /// Safety advice was asked for.
    Safety,
}

/// earthquake alerts: the latest quake as a notice with its magnitude and place, and all recent quakes with depth and time in a table.
#[component]
pub fn EarthquakeFeed(props: EarthquakeFeedProps, cx: Scope<EarthquakeFeedEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let mag = move |i: usize| props.magnitudes.with(|m| m.get(i).copied().unwrap_or(0.0));
            let rows = move || props.places.with(|p| (0..p.len()).map(|i| vec![SharedString::from(format!("{:.1}", mag(i))), p[i].clone(), SharedString::from(format!("{:.0}", props.depths.with(|d| d.get(i).copied().unwrap_or(0.0)))), props.times.with(|t| cell(t, i))]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    notification().title(Prop::bind(move || SharedString::from(copy::EQ_LATEST().replace("{m}", &format!("{:.1}", mag(0))).replace("{place}", &props.places.with(|p| cell(p, 0))))))
                        .body(copy::EQ_BODY()).time(Prop::bind(move || props.times.with(|t| cell(t, 0)))).actions(split(copy::EQ_ACTIONS())).unread(copy::EQ_NEW()).lit(true)
                        .variant(Prop::bind(move || match props.variant.get() { EarthquakeFeedVariant::Card => NotificationVariant::Card, EarthquakeFeedVariant::Row => NotificationVariant::Row }))
                        .on_action(move |i: &u32| if *i == 0 { cx.emit(EarthquakeFeedEvent::Open(0)) } else { cx.emit(EarthquakeFeedEvent::Safety) })
                )
                .child(
                    data_table().label(copy::EQ_RECENT()).columns(split(copy::EQ_COLUMNS())).rows(Prop::bind(rows)).empty(copy::EQ_NONE()).sort(copy::EQ_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(EarthquakeFeedEvent::Open(*i)))
                )
        })
    })
}
