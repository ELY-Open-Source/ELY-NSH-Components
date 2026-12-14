//! 1842 CarbonOffset: offsetting the trip's carbon: its tonnes on a gauge, the projects to fund as cards with their price, and a key to pay that spins while it pays. (compose f117ead0)

use ely_nsh_base::{GaugeChartVariant, LoadingButtonVariant, RadioGroupVariant, StackVariant, gauge_chart, loading_button, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CarbonOffset`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CarbonOffsetProps {
    /// The trip's carbon, in tonnes.
    #[prop(default)]
    pub tonnes: Prop<f64>,
    /// The projects.
    #[prop(default)]
    pub projects: Prop<Vec<SharedString>>,
    /// Each project's price for this trip, as shown.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// Payment is under way.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<CarbonOffsetVariant>,
}

/// The looks of [`CarbonOffset`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarbonOffsetVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// What a [`CarbonOffset`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarbonOffsetEvent {
    /// Offset was pressed with the project.
    #[args(project)]
    Offset(u32),
}

/// offsetting the trip's carbon: its tonnes on a gauge, the projects to fund as cards with their price, and a key to pay that spins while it pays.
#[component]
pub fn CarbonOffset(props: CarbonOffsetProps, cx: Scope<CarbonOffsetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::CF_LABEL()).value(props.tonnes).max(5.0).unit(copy::CF_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { CarbonOffsetVariant::Arc => GaugeChartVariant::Arc, CarbonOffsetVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    radio_group().label(copy::CF_PROJECTS()).items(props.projects).meta(props.prices).value(Prop::bind(move || pick.get())).variant(RadioGroupVariant::Card)
                        .on_change(move |i: &u32| pick.set(*i))
                )
                .child(
                    loading_button().label(copy::CF_OFFSET()).loading(props.loading).variant(LoadingButtonVariant::Accent).on_press(move || cx.emit(CarbonOffsetEvent::Offset(pick.get_untracked())))
                )
        })
    })
}
