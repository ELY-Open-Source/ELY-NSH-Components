//! 1502 DimmerSlider: a wall dimmer: a tall slider for the level, and a row of lamps that fill with it. (compose 7fde77d6)

use ely_nsh_base::{LedBarVariant, NumberRange, SliderVariant, StackVariant, led_bar, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DimmerSlider`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DimmerSliderProps {
    /// The light it dims.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The level, 0 to 100.
    #[prop(default)]
    pub level: Prop<f64>,
    /// Block or dot lamps.
    #[prop(default)]
    pub variant: Prop<DimmerSliderVariant>,
}

/// The looks of [`DimmerSlider`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DimmerSliderVariant {
    /// Block lamps.
    #[default]
    Block,
    /// Dot lamps.
    Dot,
}

/// What a [`DimmerSlider`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DimmerSliderEvent {
    /// The level moved.
    #[args(percent)]
    Change(f64),
}

/// a wall dimmer: a tall slider for the level, and a row of lamps that fill with it.
#[component]
pub fn DimmerSlider(props: DimmerSliderProps, cx: Scope<DimmerSliderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let level = signal(props.level.get_untracked());
            effect(move || level.set(props.level.get()));
            stack().variant(StackVariant::Row)
                .child(
                    slider().label(props.name).format(copy::DS_PERCENT()).value(Prop::bind(move || vec![level.get()])).range(NumberRange::new(0.0, 100.0, 1.0)).variant(SliderVariant::Vertical)
                        .on_change(move |v: &Vec<f64>| { let x = v.first().copied().unwrap_or(0.0); level.set(x); cx.emit(DimmerSliderEvent::Change(x)) })
                )
                .child(
                    led_bar().label(copy::DS_LAMPS()).value(Prop::bind(move || (level.get() / 100.0) as f32)).readout(copy::DS_PERCENT()).segments(10)
                        .variant(Prop::bind(move || match props.variant.get() { DimmerSliderVariant::Block => LedBarVariant::Block, DimmerSliderVariant::Dot => LedBarVariant::Dot }))
                )
        })
    })
}
