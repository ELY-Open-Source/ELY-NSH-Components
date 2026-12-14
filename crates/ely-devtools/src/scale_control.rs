//! 1242 ScaleControl: scaling a service by hand: the replicas running on a seven-segment readout, keys to step the target down or up, the target on a slider between the bounds, and an apply key that spins while it scales. (compose 849b3d11)

use ely_nsh_base::{ButtonGroupVariant, LoadingButtonVariant, NumberRange, SegmentDisplayVariant, Size, SliderVariant, StackVariant, button_group, loading_button, segment_display, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScaleControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScaleControlProps {
    /// The replicas running.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The fewest replicas.
    #[prop(default)]
    pub min: Prop<u32>,
    /// The most replicas.
    #[prop(default)]
    pub max: Prop<u32>,
    /// A scale is in progress.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<ScaleControlVariant>,
}

/// The looks of [`ScaleControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScaleControlVariant {
    /// LED.
    #[default]
    Led,
    /// LCD.
    Lcd,
}

/// What a [`ScaleControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScaleControlEvent {
    /// A new replica count was applied.
    #[args(replicas)]
    Apply(u32),
}

/// scaling a service by hand: the replicas running on a seven-segment readout, keys to step the target down or up, the target on a slider between the bounds, and an apply key that spins while it scales.
#[component]
pub fn ScaleControl(props: ScaleControlProps, cx: Scope<ScaleControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let target = signal(props.current.get_untracked() as f64);
            effect(move || target.set(props.current.get() as f64));
            let clamp = move |v: f64| v.clamp(props.min.get() as f64, props.max.get().max(props.min.get()) as f64);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::SC_RUNNING()).value(Prop::bind(move || SharedString::from(props.current.get().to_string()))).unit(copy::SC_UNIT()).places(3).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { ScaleControlVariant::Led => SegmentDisplayVariant::Led, ScaleControlVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            button_group().label(copy::SC_STEP()).items(Prop::bind(move || ely_nsh_base::copy::parts(copy::SC_STEPS()).into_iter().map(SharedString::from).collect::<Vec<_>>())).variant(ButtonGroupVariant::Outline).size(Size::Small)
                                .on_press(move |i: &u32| target.set(clamp(target.get() + if *i == 0 { -1.0 } else { 1.0 })))
                        )
                )
                .child(
                    slider().label(copy::SC_TARGET()).value(Prop::bind(move || vec![target.get()])).range(Prop::bind(move || NumberRange::new(props.min.get() as f64, props.max.get().max(props.min.get() + 1) as f64, 1.0))).format(copy::SC_FORMAT())
                        .variant(SliderVariant::Steps).size(Size::Small).on_change(move |v: &Vec<f64>| target.set(v.first().copied().unwrap_or(0.0)))
                )
                .child(
                    loading_button().label(copy::SC_APPLY()).loading(props.loading).variant(LoadingButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ScaleControlEvent::Apply(target.get() as u32)))
                )
        })
    })
}
