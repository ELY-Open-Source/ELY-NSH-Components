//! 1729 PickupPin: where to be picked up: the nearby spots plotted around the rider, the chosen spot's address and walk, and a key to confirm it. (compose f117ead0)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, ScatterChartVariant, StackVariant, button, description_list, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PickupPin`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PickupPinProps {
    /// The rider and the spots: `[series, x, y, size]`, metres east and north.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// The chosen spot's address.
    #[prop(default)]
    pub address: Prop<SharedString>,
    /// The walk to it, as shown.
    #[prop(default)]
    pub walk: Prop<SharedString>,
    /// Dots or sized dots.
    #[prop(default)]
    pub variant: Prop<PickupPinVariant>,
}

/// The looks of [`PickupPin`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PickupPinVariant {
    /// Dots.
    #[default]
    Dots,
    /// Dots sized by how busy the spot is.
    Sized,
}

/// What a [`PickupPin`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickupPinEvent {
    /// Confirm was pressed.
    Confirm,
}

/// where to be picked up: the nearby spots plotted around the rider, the chosen spot's address and walk, and a key to confirm it.
#[component]
pub fn PickupPin(props: PickupPinProps, cx: Scope<PickupPinEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::PU_MAP()).series(split(copy::PU_SERIES())).points(props.points).units(split(copy::PU_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { PickupPinVariant::Dots => ScatterChartVariant::Scatter, PickupPinVariant::Sized => ScatterChartVariant::Bubble }))
                )
                .child(
                    description_list().title(copy::PU_TITLE()).terms(split(copy::PU_TERMS())).details(Prop::bind(move || vec![props.address.get(), props.walk.get()])).variant(DescriptionListVariant::Rows)
                )
                .child(
                    button().label(copy::PU_CONFIRM()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PickupPinEvent::Confirm))
                )
        })
    })
}
