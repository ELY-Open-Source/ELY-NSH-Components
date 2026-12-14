//! 1362 GraphicEq: a graphic equalizer: a fader per fixed band, a preset to load, and a key to flatten every band. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, FaderBankEvent, FaderBankVariant, Size, StackVariant, button, dropdown_menu, fader_bank, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GraphicEq`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GraphicEqProps {
    /// The band names, low to high.
    #[prop(default)]
    pub bands: Prop<Vec<SharedString>>,
    /// Each band's gain, 0 to 1 of ±12 dB.
    #[prop(default)]
    pub gains: Prop<Vec<f32>>,
    /// The presets.
    #[prop(default)]
    pub presets: Prop<Vec<SharedString>>,
    /// Strips or flush faders.
    #[prop(default)]
    pub variant: Prop<GraphicEqVariant>,
}

/// The looks of [`GraphicEq`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GraphicEqVariant {
    /// Strips.
    #[default]
    Strips,
    /// Flush faders.
    Flush,
}

/// What a [`GraphicEq`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GraphicEqEvent {
    /// A band moved.
    #[args(band, gain)]
    Change(u32, f32),
    /// A preset was chosen.
    #[args(preset)]
    Preset(u32),
    /// Flat was pressed.
    Flat,
}

/// a graphic equalizer: a fader per fixed band, a preset to load, and a key to flatten every band.
#[component]
pub fn GraphicEq(props: GraphicEqProps, cx: Scope<GraphicEqEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let gains = signal(props.gains.get_untracked());
            effect(move || gains.set(props.gains.get()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::GE_PRESET()).trigger(copy::GE_PICK()).checked(copy::GE_CHECKED()).items(props.presets).size(Size::Small).on_change(move |i: &u32| cx.emit(GraphicEqEvent::Preset(*i)))
                        )
                        .child(
                            button().label(copy::GE_FLAT()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { gains.update(|g| g.iter_mut().for_each(|x| *x = 0.5)); cx.emit(GraphicEqEvent::Flat) })
                        )
                )
                .child(
                    fader_bank().label(copy::GE_BANK()).channels(props.bands).labels(split(copy::GE_WORDS())).values(Prop::bind(move || gains.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { GraphicEqVariant::Strips => FaderBankVariant::Strips, GraphicEqVariant::Flush => FaderBankVariant::Flush }))
                        .on_change(move |e: &FaderBankEvent| { let FaderBankEvent::Change(b, v) = e; gains.update(|g| if let Some(x) = g.get_mut(*b as usize) { *x = *v }); cx.emit(GraphicEqEvent::Change(*b, *v)) })
                )
        })
    })
}
