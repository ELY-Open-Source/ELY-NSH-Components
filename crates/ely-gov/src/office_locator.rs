//! 2429 OfficeLocator: finding a service hall: the halls plotted on a map grid, the halls in a list, and the chosen hall's address and hours with a directions key. (compose 13cd6e1b)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, ScatterChartVariant, Size, StackVariant, button, description_list, list, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OfficeLocator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OfficeLocatorProps {
    /// The halls.
    #[prop(default)]
    pub offices: Prop<Vec<SharedString>>,
    /// Each hall: east and north, in km.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Each hall's address.
    #[prop(default)]
    pub addresses: Prop<Vec<SharedString>>,
    /// Each hall's opening hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<OfficeLocatorVariant>,
}

/// The looks of [`OfficeLocator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OfficeLocatorVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`OfficeLocator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OfficeLocatorEvent {
    /// Directions were asked for.
    #[args(office)]
    Directions(u32),
}

/// finding a service hall: the halls plotted on a map grid, the halls in a list, and the chosen hall's address and hours with a directions key.
#[component]
pub fn OfficeLocator(props: OfficeLocatorProps, cx: Scope<OfficeLocatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let cell = |v: &Vec<SharedString>, i: u32| v.get(i as usize).cloned().unwrap_or_default();
            let marks = move || props.points.with(|p| p.iter().enumerate().map(|(i, xy)| vec![if i as u32 == at.get() { 1.0 } else { 0.0 }, xy.first().copied().unwrap_or(0.0), xy.get(1).copied().unwrap_or(0.0), 1.0]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::OL_MAP()).series(split(copy::OL_SERIES())).points(Prop::bind(marks)).units(split(copy::OL_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { OfficeLocatorVariant::Scatter => ScatterChartVariant::Scatter, OfficeLocatorVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    list().label(copy::OL_HALLS()).items(props.offices).descriptions(props.addresses).empty(copy::OL_NONE()).size(Size::Small).on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    description_list().title(Prop::bind(move || props.offices.with(|o| cell(o, at.get())))).terms(split(copy::OL_TERMS()))
                        .details(Prop::bind(move || vec![props.addresses.with(|a| cell(a, at.get())), props.hours.with(|h| cell(h, at.get()))])).variant(DescriptionListVariant::Rows)
                )
                .child(
                    button().label(copy::OL_GO()).variant(ButtonVariant::Outline).on_press(move || cx.emit(OfficeLocatorEvent::Directions(at.get())))
                )
        })
    })
}
