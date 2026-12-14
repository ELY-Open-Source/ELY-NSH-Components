//! 0816 LaneProfitability: which lanes make money: each lane plotted by volume against margin, and the lanes in a table sorted by the key picked from a menu. (compose ad5a89da)

use ely_nsh_base::{DataTableVariant, ScatterChartVariant, Size, SortDirection, SortMenuEvent, StackVariant, data_table, scatter_chart, sort_menu, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LaneProfitability`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LaneProfitabilityProps {
    /// The lanes.
    #[prop(default)]
    pub lanes: Prop<Vec<SharedString>>,
    /// Each lane's shipments.
    #[prop(default)]
    pub volumes: Prop<Vec<f64>>,
    /// Each lane's margin percent.
    #[prop(default)]
    pub margins: Prop<Vec<f64>>,
    /// Each lane's revenue.
    #[prop(default)]
    pub revenue: Prop<Vec<f64>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<LaneProfitabilityVariant>,
}

/// The looks of [`LaneProfitability`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LaneProfitabilityVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`LaneProfitability`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LaneProfitabilityEvent {
    /// A lane was opened.
    #[args(lane)]
    Open(u32),
}

/// which lanes make money: each lane plotted by volume against margin, and the lanes in a table sorted by the key picked from a menu.
#[component]
pub fn LaneProfitability(props: LaneProfitabilityProps, cx: Scope<LaneProfitabilityEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let key = signal(1u32);
            let down = signal(true);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let num = move |i: usize| match key.get() { 0 => props.volumes.with(|v| v.get(i).copied().unwrap_or_default()), 1 => props.margins.with(|v| v.get(i).copied().unwrap_or_default()), _ => props.revenue.with(|v| v.get(i).copied().unwrap_or_default()) };
            let order = move || { let mut o = (0..props.lanes.with(|l| l.len())).collect::<Vec<_>>(); o.sort_by(|a, b| num(*a).total_cmp(&num(*b))); if down.get() { o.reverse() } o };
            let cell = |v: &Vec<f64>, i: usize, d: usize| SharedString::from(format!("{:.d$}", v.get(i).copied().unwrap_or_default()));
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::LN_PLOT()).series(split(copy::LN_SERIES())).units(split(copy::LN_UNITS()))
                        .points(Prop::bind(move || props.volumes.with(|v| props.margins.with(|m| v.iter().enumerate().map(|(i, x)| vec![if m.get(i).copied().unwrap_or_default() < 0.0 { 1.0 } else { 0.0 }, *x, m.get(i).copied().unwrap_or_default()]).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { LaneProfitabilityVariant::Scatter => ScatterChartVariant::Scatter, LaneProfitabilityVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    sort_menu().label(copy::LN_SORT()).keys(split(copy::LN_KEYS())).value(Prop::bind(move || key.get())).direction(Prop::bind(move || if down.get() { SortDirection::Descending } else { SortDirection::Ascending }))
                        .ascending(copy::LN_UP()).descending(copy::LN_DOWN()).trigger(copy::LN_TRIGGER())
                        .on_change(move |e: &SortMenuEvent| { let SortMenuEvent::Change(k, asc) = e; key.set(*k); down.set(!*asc) })
                )
                .child(
                    data_table().label(copy::LN_TABLE()).columns(split(copy::LN_COLUMNS())).empty(copy::LN_EMPTY()).variant(DataTableVariant::Outline).size(Size::Small)
                        .rows(Prop::bind(move || props.lanes.with(|l| props.volumes.with(|v| props.margins.with(|m| props.revenue.with(|r| order().into_iter().map(|i| vec![l[i].clone(), cell(v, i, 0), cell(m, i, 1), cell(r, i, 0)]).collect::<Vec<_>>()))))))
                        .on_select(move |i: &u32| if let Some(&at) = order().get(*i as usize) { cx.emit(LaneProfitabilityEvent::Open(at as u32)) })
                )
        })
    })
}
