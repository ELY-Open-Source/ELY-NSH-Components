//! 0920 HydrationTracker: water drunk today: a bar of lamps filling toward the goal, the total in millilitres, and keys to add a glass or bottle. (compose 3d84b62d)

use ely_nsh_base::{LedBarVariant, PanelVariant, Size, button_group, led_bar, number_display, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HydrationTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HydrationTrackerProps {
    /// Millilitres drunk so far.
    #[prop(default)]
    pub drunk: Prop<f64>,
    /// The daily goal, millilitres.
    #[prop(default)]
    pub goal: Prop<f64>,
    /// The serving sizes offered, millilitres.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// Blocks or dots.
    #[prop(default)]
    pub variant: Prop<HydrationTrackerVariant>,
}

/// The looks of [`HydrationTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HydrationTrackerVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// What a [`HydrationTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HydrationTrackerEvent {
    /// A serving was added.
    #[args(millilitres)]
    Drink(f64),
}

/// water drunk today: a bar of lamps filling toward the goal, the total in millilitres, and keys to add a glass or bottle.
#[component]
pub fn HydrationTracker(props: HydrationTrackerProps, cx: Scope<HydrationTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let total = signal(0.0f64);
            effect(move || total.set(props.drunk.get()));
            panel().title(copy::HY_TITLE()).meta(Prop::bind(move || SharedString::from(copy::HY_GOAL().replace("{n}", &format!("{:.0}", props.goal.get()))))).variant(PanelVariant::Inset)
                .child(
                    led_bar().label(copy::HY_LEVEL()).value(Prop::bind(move || if props.goal.get() > 0.0 { (total.get() / props.goal.get()).min(1.0) as f32 } else { 0.0 })).readout(copy::HY_READOUT()).segments(10)
                        .variant(Prop::bind(move || match props.variant.get() { HydrationTrackerVariant::Block => LedBarVariant::Block, HydrationTrackerVariant::Dot => LedBarVariant::Dot }))
                )
                .child(
                    number_display().label(copy::HY_TOTAL()).value(Prop::bind(move || total.get())).unit(copy::HY_ML()).size(Size::Large)
                )
                .child(
                    button_group().label(copy::HY_ADD()).items(Prop::bind(move || props.sizes.with(|s| s.iter().map(|x| SharedString::from(copy::HY_CUP().replace("{n}", &format!("{x:.0}")))).collect::<Vec<_>>())))
                        .on_press(move |i: &u32| { let x = props.sizes.with(|s| s.get(*i as usize).copied().unwrap_or(0.0)); total.update(|t| *t += x); cx.emit(HydrationTrackerEvent::Drink(x)) })
                )
        })
    })
}
