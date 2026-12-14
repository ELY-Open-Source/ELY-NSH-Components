//! 1449 ApertureDial: the aperture ring stepping through the f-stops, with a line on how deep the focus runs. (compose dd463052)

use ely_nsh_base::{EndlessEncoderVariant, StackVariant, TextVariant, endless_encoder, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ApertureDial`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ApertureDialProps {
    /// The f-stops, wide to narrow.
    #[prop(default)]
    pub stops: Prop<Vec<SharedString>>,
    /// The stop chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A ringed or bare dial.
    #[prop(default)]
    pub variant: Prop<ApertureDialVariant>,
}

/// The looks of [`ApertureDial`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ApertureDialVariant {
    /// A ringed dial.
    #[default]
    Ring,
    /// A bare dial.
    Bare,
}

/// What a [`ApertureDial`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ApertureDialEvent {
    /// Another stop was chosen.
    #[args(stop)]
    Change(u32),
}

/// the aperture ring stepping through the f-stops, with a line on how deep the focus runs.
#[component]
pub fn ApertureDial(props: ApertureDialProps, cx: Scope<ApertureDialEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let chosen = signal(props.value.get_untracked());
            effect(move || chosen.set(props.value.get()));
            let depth = move || SharedString::from(ely_nsh_base::copy::parts(copy::AP_DEPTH()).into_iter().nth(if chosen.get() * 3 < props.stops.with(|s| s.len() as u32) { 0 } else if chosen.get() * 3 < props.stops.with(|s| s.len() as u32) * 2 { 1 } else { 2 }).unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    endless_encoder().label(copy::AP_LABEL()).items(props.stops).value(Prop::bind(move || chosen.get())).readout(copy::AP_READOUT())
                        .variant(Prop::bind(move || match props.variant.get() { ApertureDialVariant::Ring => EndlessEncoderVariant::Ring, ApertureDialVariant::Bare => EndlessEncoderVariant::Bare }))
                        .on_change(move |i: &u32| { chosen.set(*i); cx.emit(ApertureDialEvent::Change(*i)) })
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(depth))
                )
        })
    })
}
