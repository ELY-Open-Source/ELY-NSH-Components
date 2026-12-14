//! 0761 LoadPlanner: filling a truck: orders ticked onto it, its weight and volume against capacity as lamp bars, an overload called out before loading. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CalloutVariant, CheckboxGroupVariant, LedBarVariant, StackVariant, button, callout, checkbox_group, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoadPlanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoadPlannerProps {
    /// The orders waiting.
    #[prop(default)]
    pub orders: Prop<Vec<SharedString>>,
    /// Each order's weight in kilograms.
    #[prop(default)]
    pub weights: Prop<Vec<f64>>,
    /// Each order's volume in cubic metres.
    #[prop(default)]
    pub volumes: Prop<Vec<f64>>,
    /// The truck's weight and volume limits.
    #[prop(default)]
    pub capacity: Prop<Vec<f64>>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<LoadPlannerVariant>,
}

/// The looks of [`LoadPlanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoadPlannerVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// What a [`LoadPlanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoadPlannerEvent {
    /// The ticked orders were loaded.
    #[args(orders)]
    Load(Vec<String>),
}

/// filling a truck: orders ticked onto it, its weight and volume against capacity as lamp bars, an overload called out before loading.
#[component]
pub fn LoadPlanner(props: LoadPlannerProps, cx: Scope<LoadPlannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(Vec::<SharedString>::new());
            let sum = move |v: Vec<f64>| props.orders.with(|o| ticked.with(|t| o.iter().enumerate().filter(|(_, x)| t.contains(x)).map(|(i, _)| v.get(i).copied().unwrap_or_default()).sum::<f64>()));
            let cap = move |i: usize| props.capacity.with(|c| c.get(i).copied().unwrap_or(1.0)).max(f64::MIN_POSITIVE);
            let share = move |i: usize| sum(if i == 0 { props.weights.get() } else { props.volumes.get() }) / cap(i);
            let over = move || share(0) > 1.0 || share(1) > 1.0;
            let look = move || match props.variant.get() { LoadPlannerVariant::Block => LedBarVariant::Block, LoadPlannerVariant::Dot => LedBarVariant::Dot };
            let warning = dynamic(move || if over() { callout().title(copy::LP_OVER()).body(copy::LP_OVER_BODY()).variant(CalloutVariant::Warning).into_element() } else { stack().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    led_bar().label(copy::LP_WEIGHT()).value(Prop::bind(move || share(0).min(1.0) as f32)).readout(Prop::bind(move || SharedString::from(format!("{:.0}%", share(0) * 100.0)))).segments(10).variant(Prop::bind(look))
                )
                .child(
                    led_bar().label(copy::LP_VOLUME()).value(Prop::bind(move || share(1).min(1.0) as f32)).readout(Prop::bind(move || SharedString::from(format!("{:.0}%", share(1) * 100.0)))).segments(10).variant(Prop::bind(look))
                )
                .child(
                    warning
                )
                .child(
                    checkbox_group().label(copy::LP_ORDERS()).items(props.orders).value(Prop::bind(move || ticked.get())).variant(CheckboxGroupVariant::List)
                        .meta(Prop::bind(move || props.weights.with(|w| props.volumes.with(|v| w.iter().enumerate().map(|(i, kg)| SharedString::from(copy::LP_SIZE().replace("{kg}", &format!("{kg:.0}")).replace("{m3}", &format!("{:.1}", v.get(i).copied().unwrap_or_default())))).collect::<Vec<_>>()))))
                        .on_change(move |v: &Vec<String>| ticked.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    button().label(copy::LP_LOAD()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || over() || ticked.with(|t| t.is_empty())))
                        .on_press(move || cx.emit(LoadPlannerEvent::Load(ticked.with(|t| t.iter().map(|s| s.to_string()).collect()))))
                )
        })
    })
}
