//! 2453 ResourceDeployment: sending resources: what is free and out for each kind in bars, then the kind, how many and where to send them, and a send key. (compose 13cd6e1b)

use ely_nsh_base::{BarChartVariant, ButtonVariant, NumberFieldVariant, NumberRange, Size, StackVariant, bar_chart, button, number_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ResourceDeployment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResourceDeploymentProps {
    /// The resource kinds.
    #[prop(default)]
    pub resources: Prop<Vec<SharedString>>,
    /// How many of each are free.
    #[prop(default)]
    pub free: Prop<Vec<f64>>,
    /// How many of each are out.
    #[prop(default)]
    pub out: Prop<Vec<f64>>,
    /// Where they can go.
    #[prop(default)]
    pub sites: Prop<Vec<SharedString>>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<ResourceDeploymentVariant>,
}

/// The looks of [`ResourceDeployment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResourceDeploymentVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// Stacked bars.
    Stacked,
}

/// What a [`ResourceDeployment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResourceDeploymentEvent {
    /// Resources were sent.
    #[args(resource, count, site)]
    Send(u32, u32, u32),
}

/// sending resources: what is free and out for each kind in bars, then the kind, how many and where to send them, and a send key.
#[component]
pub fn ResourceDeployment(props: ResourceDeploymentProps, cx: Scope<ResourceDeploymentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kind = signal(0u32);
            let count = signal(1.0f64);
            let site = signal(0u32);
            let room = move || props.free.with(|f| f.get(kind.get() as usize).copied().unwrap_or(0.0));
            let amount = move || count.get().clamp(1.0, room().max(1.0));
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::RD_STOCK()).series(split(copy::RD_SERIES())).values(Prop::bind(move || vec![props.free.get(), props.out.get()])).categories(props.resources).unit(copy::RD_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { ResourceDeploymentVariant::Grouped => BarChartVariant::Grouped, ResourceDeploymentVariant::Stacked => BarChartVariant::Stacked }))
                )
                .child(
                    segmented_control().label(copy::RD_KIND()).items(props.resources).value(Prop::bind(move || kind.get())).size(Size::Small).on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    number_field().label(copy::RD_COUNT()).hint(Prop::bind(move || SharedString::from(copy::RD_FREE().replace("{n}", &format!("{:.0}", room()))))).value(Prop::bind(amount))
                        .range(Prop::bind(move || NumberRange::new(1.0, room().max(1.0), 1.0))).variant(NumberFieldVariant::Stepper).on_change(move |v: &f64| count.set(*v))
                )
                .child(
                    segmented_control().label(copy::RD_SITE()).items(props.sites).value(Prop::bind(move || site.get())).size(Size::Small).on_change(move |i: &u32| site.set(*i))
                )
                .child(
                    button().label(copy::RD_SEND()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || room() < 1.0))
                        .on_press(move || cx.emit(ResourceDeploymentEvent::Send(kind.get(), amount() as u32, site.get())))
                )
        })
    })
}
