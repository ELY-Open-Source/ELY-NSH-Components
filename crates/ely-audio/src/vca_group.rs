//! 1306 VcaGroup: a VCA that rides several faders at once: its name and fader, the member tracks with their own levels, and a key to spill them out. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, FaderVariant, SilkscreenLabelVariant, Size, StackVariant, button, description_list, fader, mono_readout, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VcaGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VcaGroupProps {
    /// The VCA name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The tracks it rides.
    #[prop(default)]
    pub members: Prop<Vec<SharedString>>,
    /// Each member's own level, as shown.
    #[prop(default)]
    pub trims: Prop<Vec<SharedString>>,
    /// The VCA level in dB, -60 to 6.
    #[prop(default)]
    pub level: Prop<f32>,
    /// Outline or accent fader.
    #[prop(default)]
    pub variant: Prop<VcaGroupVariant>,
}

/// The looks of [`VcaGroup`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VcaGroupVariant {
    /// An outlined fader.
    #[default]
    Outline,
    /// An accent fader.
    Accent,
}

/// What a [`VcaGroup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VcaGroupEvent {
    /// The VCA fader moved.
    #[args(db)]
    Level(f32),
    /// Spill was pressed.
    Spill,
}

/// a VCA that rides several faders at once: its name and fader, the member tracks with their own levels, and a key to spill them out.
#[component]
pub fn VcaGroup(props: VcaGroupProps, cx: Scope<VcaGroupEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ride = signal(props.level.get_untracked());
            effect(move || ride.set(props.level.get()));
            stack().variant(StackVariant::Row)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            silkscreen_label().text(props.name).variant(SilkscreenLabelVariant::Bracket).size(Size::Small)
                        )
                        .child(
                            fader().label(props.name).value(Prop::bind(move || ride.get())).min(-60.0).max(6.0).step(0.5).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { VcaGroupVariant::Outline => FaderVariant::Outline, VcaGroupVariant::Accent => FaderVariant::Accent }))
                                .on_change(move |v: &f32| { ride.set(*v); cx.emit(VcaGroupEvent::Level(*v)) })
                        )
                        .child(
                            mono_readout().label(copy::VC_LEVEL()).value(Prop::bind(move || SharedString::from(format!("{:+.1}", ride.get())))).unit(copy::VC_UNIT()).places(5).size(Size::Small)
                        )
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            description_list().title(copy::VC_MEMBERS()).terms(props.members).details(props.trims).variant(DescriptionListVariant::Cells)
                        )
                        .child(
                            button().label(copy::VC_SPILL()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(VcaGroupEvent::Spill))
                        )
                )
        })
    })
}
