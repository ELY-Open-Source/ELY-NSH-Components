//! 2440 IotSensorMap: the city's sensors on a map grid: sensor kinds to show or hide, the sensors plotted by kind, and how many are online, offline and alarming. (compose 5fb7f096)

use ely_nsh_base::{ChipSelectVariant, ScatterChartVariant, Size, StackVariant, StatusBarVariant, chip_select, scatter_chart, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IotSensorMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IotSensorMapProps {
    /// The sensor kinds.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each sensor: kind, east, north, reading.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Online, offline and alarming counts.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<IotSensorMapVariant>,
}

/// The looks of [`IotSensorMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IotSensorMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`IotSensorMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IotSensorMapEvent {
    /// The kinds shown changed.
    #[args(kinds)]
    Show(Vec<String>),
}

/// the city's sensors on a map grid: sensor kinds to show or hide, the sensors plotted by kind, and how many are online, offline and alarming.
#[component]
pub fn IotSensorMap(props: IotSensorMapProps, cx: Scope<IotSensorMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = signal(props.kinds.get_untracked());
            effect(move || shown.set(props.kinds.get()));
            let on = move |k: f64| props.kinds.with(|n| n.get(k as usize).is_some_and(|x| shown.with(|s| s.contains(x))));
            let visible = move || props.points.with(|p| p.iter().filter(|r| on(r.first().copied().unwrap_or(0.0))).cloned().collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::IS_KINDS()).items(props.kinds).value(Prop::bind(move || shown.get())).variant(ChipSelectVariant::Outline).size(Size::Small)
                        .on_change(move |v: &Vec<String>| { shown.set(v.iter().map(|x| SharedString::from(x.clone())).collect()); cx.emit(IotSensorMapEvent::Show(v.clone())) })
                )
                .child(
                    scatter_chart().label(copy::IS_MAP()).series(props.kinds).points(Prop::bind(visible)).units(split(copy::IS_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { IotSensorMapVariant::Scatter => ScatterChartVariant::Scatter, IotSensorMapVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    status_bar().label(copy::IS_HEALTH()).items(split(copy::IS_STATES())).values(props.counts).variant(StatusBarVariant::Bar)
                )
        })
    })
}
