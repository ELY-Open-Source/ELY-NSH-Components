//! 1356 SaturationPanel: saturation: the kind of warmth as a list, the drive on a knob and as a figure, and the wave's shape once it is driven. (compose 39f40aa2)

use ely_nsh_base::{MonoReadoutVariant, OscilloscopeVariant, RadioGroupVariant, Size, StackVariant, knob, mono_readout, oscilloscope, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SaturationPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SaturationPanelProps {
    /// The saturation kinds.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// The kind in use.
    #[prop(default)]
    pub kind: Prop<u32>,
    /// The drive in dB, 0 to 24.
    #[prop(default)]
    pub drive: Prop<f32>,
    /// One period of the driven wave, -1 to 1.
    #[prop(default)]
    pub samples: Prop<Vec<f32>>,
    /// LCD or frame figure.
    #[prop(default)]
    pub variant: Prop<SaturationPanelVariant>,
}

/// The looks of [`SaturationPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SaturationPanelVariant {
    /// An LCD figure.
    #[default]
    Lcd,
    /// A framed figure.
    Frame,
}

/// What a [`SaturationPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SaturationPanelEvent {
    /// Another kind was chosen.
    #[args(kind)]
    Kind(u32),
    /// The drive moved.
    #[args(db)]
    Drive(f32),
}

/// saturation: the kind of warmth as a list, the drive on a knob and as a figure, and the wave's shape once it is driven.
#[component]
pub fn SaturationPanel(props: SaturationPanelProps, cx: Scope<SaturationPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let drive = signal(props.drive.get_untracked());
            effect(move || drive.set(props.drive.get()));
            stack().variant(StackVariant::Row)
                .child(
                    radio_group().label(copy::SA_KIND()).items(props.kinds).value(props.kind).variant(RadioGroupVariant::List).size(Size::Small).on_change(move |i: &u32| cx.emit(SaturationPanelEvent::Kind(*i)))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            knob().label(copy::SA_DRIVE()).value(Prop::bind(move || drive.get())).min(0.0).max(24.0).step(0.1).on_change(move |v: &f32| { drive.set(*v); cx.emit(SaturationPanelEvent::Drive(*v)) })
                        )
                        .child(
                            mono_readout().label(copy::SA_FIGURE()).value(Prop::bind(move || SharedString::from(format!("{:.1}", drive.get())))).unit(copy::SA_UNIT()).places(4).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { SaturationPanelVariant::Lcd => MonoReadoutVariant::Lcd, SaturationPanelVariant::Frame => MonoReadoutVariant::Frame }))
                        )
                )
                .child(
                    oscilloscope().label(copy::SA_SHAPE()).samples(props.samples).rate(0.0).variant(OscilloscopeVariant::Outline).size(Size::Small)
                )
        })
    })
}
