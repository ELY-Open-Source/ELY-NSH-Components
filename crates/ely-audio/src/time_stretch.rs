//! 1340 TimeStretch: changing a clip's length without changing its pitch: the stretch ratio on a knob, the old and new tempo, and the stretch method. (compose 39f40aa2)

use ely_nsh_base::{MonoReadoutVariant, Size, StackVariant, knob, mono_readout, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TimeStretch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TimeStretchProps {
    /// The clip's own tempo.
    #[prop(default)]
    pub tempo: Prop<f32>,
    /// The stretch, 0.5 to 2.
    #[prop(default)]
    pub ratio: Prop<f32>,
    /// The stretch methods.
    #[prop(default)]
    pub methods: Prop<Vec<SharedString>>,
    /// The method in use.
    #[prop(default)]
    pub method: Prop<u32>,
    /// LCD or frame readouts.
    #[prop(default)]
    pub variant: Prop<TimeStretchVariant>,
}

/// The looks of [`TimeStretch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TimeStretchVariant {
    /// LCD readouts.
    #[default]
    Lcd,
    /// Framed readouts.
    Frame,
}

/// What a [`TimeStretch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimeStretchEvent {
    /// The ratio moved.
    #[args(ratio)]
    Ratio(f32),
    /// Another method was chosen.
    #[args(method)]
    Method(u32),
}

/// changing a clip's length without changing its pitch: the stretch ratio on a knob, the old and new tempo, and the stretch method.
#[component]
pub fn TimeStretch(props: TimeStretchProps, cx: Scope<TimeStretchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ratio = signal(props.ratio.get_untracked());
            effect(move || ratio.set(props.ratio.get()));
            let look = move || match props.variant.get() { TimeStretchVariant::Lcd => MonoReadoutVariant::Lcd, TimeStretchVariant::Frame => MonoReadoutVariant::Frame };
            stack().variant(StackVariant::Row)
                .child(
                    knob().label(copy::TS_RATIO()).value(Prop::bind(move || ratio.get())).min(0.5).max(2.0).step(0.01).on_change(move |v: &f32| { ratio.set(*v); cx.emit(TimeStretchEvent::Ratio(*v)) })
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            mono_readout().label(copy::TS_FROM()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.tempo.get())))).unit(copy::TS_UNIT()).places(6).size(Size::Small).variant(Prop::bind(look))
                        )
                        .child(
                            mono_readout().label(copy::TS_TO()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.tempo.get() / ratio.get().max(0.01))))).unit(copy::TS_UNIT()).places(6).size(Size::Small).variant(Prop::bind(look))
                        )
                )
                .child(
                    radio_group().label(copy::TS_METHOD()).items(props.methods).value(props.method).size(Size::Small).on_change(move |i: &u32| cx.emit(TimeStretchEvent::Method(*i)))
                )
        })
    })
}
