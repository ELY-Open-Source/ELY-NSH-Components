//! 1365 DryWetKnob: the balance between the untouched and the processed sound: a fader from dry to wet with a smooth or sharp curve, and the two shares as figures. (compose 39f40aa2)

use ely_nsh_base::{CrossfaderVariant, MonoReadoutVariant, Size, StackVariant, crossfader, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DryWetKnob`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DryWetKnobProps {
    /// The wet share, 0 to 1.
    #[prop(default)]
    pub mix: Prop<f32>,
    /// The curve: 0 smooth, 1 sharp.
    #[prop(default)]
    pub curve: Prop<u32>,
    /// Slot or plate fader.
    #[prop(default)]
    pub variant: Prop<DryWetKnobVariant>,
}

/// The looks of [`DryWetKnob`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DryWetKnobVariant {
    /// A slot.
    #[default]
    Slot,
    /// A plate.
    Plate,
}

/// What a [`DryWetKnob`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DryWetKnobEvent {
    /// The mix moved.
    #[args(mix)]
    Change(f32),
    /// Another curve was chosen.
    #[args(curve)]
    Curve(u32),
}

/// the balance between the untouched and the processed sound: a fader from dry to wet with a smooth or sharp curve, and the two shares as figures.
#[component]
pub fn DryWetKnob(props: DryWetKnobProps, cx: Scope<DryWetKnobEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let wet = signal(props.mix.get_untracked());
            effect(move || wet.set(props.mix.get()));
            let share = move |w: bool| SharedString::from(format!("{:.0}", if w { wet.get() * 100.0 } else { (1.0 - wet.get()) * 100.0 }));
            stack().variant(StackVariant::Column)
                .child(
                    crossfader().label(copy::DW_FADER()).labels(split(copy::DW_SIDES())).curves(split(copy::DW_CURVES())).value(Prop::bind(move || wet.get() * 2.0 - 1.0)).curve(props.curve)
                        .variant(Prop::bind(move || match props.variant.get() { DryWetKnobVariant::Slot => CrossfaderVariant::Slot, DryWetKnobVariant::Plate => CrossfaderVariant::Plate }))
                        .on_change(move |v: &f32| { wet.set((v + 1.0) / 2.0); cx.emit(DryWetKnobEvent::Change((v + 1.0) / 2.0)) })
                        .on_curve(move |i: &u32| cx.emit(DryWetKnobEvent::Curve(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::DW_DRY()).value(Prop::bind(move || share(false))).unit(copy::DW_UNIT()).places(3).variant(MonoReadoutVariant::Frame).size(Size::Small)
                        )
                        .child(
                            mono_readout().label(copy::DW_WET()).value(Prop::bind(move || share(true))).unit(copy::DW_UNIT()).places(3).variant(MonoReadoutVariant::Frame).size(Size::Small)
                        )
                )
        })
    })
}
