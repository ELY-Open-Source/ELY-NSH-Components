//! 1695 ChargerMap: chargers around the car plotted by where they are, each dot sized by its power, filtered by kind. (compose eaaaed5c)

use ely_nsh_base::{ScatterChartVariant, Size, StackVariant, scatter_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargerMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargerMapProps {
    /// Each charger: east, north in km, then power in kW.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// The kind shown.
    #[prop(default)]
    pub filter: Prop<u32>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<ChargerMapVariant>,
}

/// The looks of [`ChargerMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargerMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`ChargerMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChargerMapEvent {
    /// Another kind was chosen.
    #[args(kind)]
    Filter(u32),
}

/// chargers around the car plotted by where they are, each dot sized by its power, filtered by kind.
#[component]
pub fn ChargerMap(props: ChargerMapProps, cx: Scope<ChargerMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CP_FILTER()).items(split(copy::CP_KINDS())).value(props.filter).size(Size::Small).on_change(move |i: &u32| cx.emit(ChargerMapEvent::Filter(*i)))
                )
                .child(
                    scatter_chart().label(copy::CP_LABEL()).series(vec![SharedString::from(copy::CP_SERIES())]).points(props.points).units(split(copy::CP_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { ChargerMapVariant::Scatter => ScatterChartVariant::Scatter, ChargerMapVariant::Bubble => ScatterChartVariant::Bubble }))
                )
        })
    })
}
