//! 0788 LockerMap: parcel lockers nearby plotted around you, each with its free compartments and distance to pick from, chosen with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, RadioGroupVariant, ScatterChartVariant, StackVariant, button, radio_group, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LockerMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LockerMapProps {
    /// The lockers.
    #[prop(default)]
    pub lockers: Prop<Vec<SharedString>>,
    /// Each one's free compartments and distance.
    #[prop(default)]
    pub free: Prop<Vec<SharedString>>,
    /// Each one's east and north kilometres from you.
    #[prop(default)]
    pub places: Prop<Vec<Vec<f64>>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<LockerMapVariant>,
}

/// The looks of [`LockerMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LockerMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`LockerMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LockerMapEvent {
    /// A locker was chosen.
    #[args(locker)]
    Choose(u32),
}

/// parcel lockers nearby plotted around you, each with its free compartments and distance to pick from, chosen with a key.
#[component]
pub fn LockerMap(props: LockerMapProps, cx: Scope<LockerMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::LX_MAP()).series(split(copy::LX_SERIES())).units(split(copy::LX_UNITS()))
                        .points(Prop::bind(move || [vec![vec![1.0, 0.0, 0.0]], props.places.get().into_iter().map(|xy| [vec![0.0], xy].concat()).collect()].concat()))
                        .variant(Prop::bind(move || match props.variant.get() { LockerMapVariant::Scatter => ScatterChartVariant::Scatter, LockerMapVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    radio_group().label(copy::LX_PICK()).items(props.lockers).hints(props.free).value(Prop::bind(move || pick.get())).variant(RadioGroupVariant::List).on_change(move |i: &u32| pick.set(*i))
                )
                .child(
                    button().label(copy::LX_CHOOSE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(LockerMapEvent::Choose(pick.get())))
                )
        })
    })
}
