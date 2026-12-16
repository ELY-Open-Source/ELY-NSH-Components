//! 2457 RiskZoneLayer: the risk zones: the risk level to show, the zones at that level in a table, and how the people at risk split by level. (compose 5fb7f096)

use ely_nsh_base::{PieChartVariant, Size, StackVariant, data_table, pie_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RiskZoneLayer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RiskZoneLayerProps {
    /// The zones.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// Each zone's risk: 0 low up to 3 extreme.
    #[prop(default)]
    pub levels: Prop<Vec<u32>>,
    /// Each zone's hazard.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// People living in each zone.
    #[prop(default)]
    pub people: Prop<Vec<f64>>,
    /// A pie or a donut.
    #[prop(default)]
    pub variant: Prop<RiskZoneLayerVariant>,
}

/// The looks of [`RiskZoneLayer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RiskZoneLayerVariant {
    /// A pie.
    #[default]
    Pie,
    /// A donut.
    Donut,
}

/// What a [`RiskZoneLayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RiskZoneLayerEvent {
    /// A zone was chosen.
    #[args(zone)]
    Select(u32),
}

/// the risk zones: the risk level to show, the zones at that level in a table, and how the people at risk split by level.
#[component]
pub fn RiskZoneLayer(props: RiskZoneLayerProps, cx: Scope<RiskZoneLayerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let show = signal(0u32);
            let level = move |i: usize| props.levels.with(|l| l.get(i).copied().unwrap_or(0));
            let shown = move || props.zones.with(|z| (0..z.len()).filter(|i| show.get() == 0 || level(*i) + 1 == show.get()).collect::<Vec<_>>());
            let rows = move || shown().into_iter().map(|i| vec![props.zones.with(|z| z[i].clone()), props.kinds.with(|k| k.get(i).cloned().unwrap_or_default()), nth(copy::RZ_RISKS(), level(i)), SharedString::from(format!("{:.0}", props.people.with(|p| p.get(i).copied().unwrap_or(0.0))))]).collect::<Vec<_>>();
            let shares = move || (0..4u32).map(|k| props.people.with(|p| p.iter().enumerate().filter(|(i, _)| level(*i) == k).map(|(_, v)| *v).sum::<f64>())).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::RZ_SHOW()).items(split(copy::RZ_FILTERS())).value(Prop::bind(move || show.get())).size(Size::Small).on_change(move |i: &u32| show.set(*i))
                )
                .child(
                    data_table().label(copy::RZ_ZONES()).columns(split(copy::RZ_COLUMNS())).rows(Prop::bind(rows)).empty(copy::RZ_NONE()).sort(copy::RZ_SORT()).size(Size::Small)
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(RiskZoneLayerEvent::Select(*n as u32)) })
                )
                .child(
                    pie_chart().label(copy::RZ_PEOPLE()).slices(split(copy::RZ_RISKS())).values(Prop::bind(shares)).unit(copy::RZ_UNIT()).total(copy::RZ_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { RiskZoneLayerVariant::Pie => PieChartVariant::Pie, RiskZoneLayerVariant::Donut => PieChartVariant::Donut }))
                )
        })
    })
}
