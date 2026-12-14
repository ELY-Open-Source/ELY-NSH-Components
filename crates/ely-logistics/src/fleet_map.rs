//! 0764 FleetMap: the fleet on a plotted plane coloured by state, a strip that narrows to moving, idle or stopped with counts, and the vehicles in that state listed. (compose ad5a89da)

use ely_nsh_base::{ListVariant, ScatterChartVariant, Size, StackVariant, list, scatter_chart, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FleetMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FleetMapProps {
    /// The vehicles.
    #[prop(default)]
    pub vehicles: Prop<Vec<SharedString>>,
    /// Each vehicle's state: 0 moving, 1 idle, 2 stopped.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each vehicle's east and north kilometres.
    #[prop(default)]
    pub places: Prop<Vec<Vec<f64>>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<FleetMapVariant>,
}

/// The looks of [`FleetMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FleetMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`FleetMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FleetMapEvent {
    /// A vehicle was picked.
    #[args(vehicle)]
    Select(u32),
}

/// the fleet on a plotted plane coloured by state, a strip that narrows to moving, idle or stopped with counts, and the vehicles in that state listed.
#[component]
pub fn FleetMap(props: FleetMapProps, cx: Scope<FleetMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let state = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || props.states.with(|s| (0..props.vehicles.with(|v| v.len())).filter(|&i| s.get(i).copied() == Some(state.get())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::FM_STATES()).items(split(copy::FM_STATE_NAMES())).current(Prop::bind(move || state.get())).on_change(move |i: &u32| state.set(*i))
                        .counts(Prop::bind(move || props.states.with(|s| (0..3u32).map(|n| SharedString::from(s.iter().filter(|&&x| x == n).count().to_string())).collect::<Vec<_>>())))
                )
                .child(
                    scatter_chart().label(copy::FM_MAP()).series(split(copy::FM_STATE_NAMES())).units(split(copy::FM_UNITS()))
                        .points(Prop::bind(move || props.places.with(|p| props.states.with(|s| p.iter().enumerate().map(|(i, xy)| [vec![s.get(i).copied().unwrap_or_default() as f64], xy.clone()].concat()).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { FleetMapVariant::Scatter => ScatterChartVariant::Scatter, FleetMapVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    list().label(copy::FM_LIST()).empty(copy::FM_EMPTY()).variant(ListVariant::Rows).size(Size::Small)
                        .items(Prop::bind(move || props.vehicles.with(|v| shown().into_iter().map(|i| v[i].clone()).collect::<Vec<_>>())))
                        .on_select(move |i: &u32| if let Some(&at) = shown().get(*i as usize) { cx.emit(FleetMapEvent::Select(at as u32)) })
                )
        })
    })
}
