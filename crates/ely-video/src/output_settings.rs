//! 1491 OutputSettings: the encoder output in one section: the encoder, the bitrate, and the keyframe interval. (compose dd463052)

use ely_nsh_base::{FormSectionVariant, NumberFieldVariant, NumberRange, Size, dropdown_menu, form_section, number_field, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutputSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutputSettingsProps {
    /// The encoders.
    #[prop(default)]
    pub encoders: Prop<Vec<SharedString>>,
    /// The bitrate in kbps.
    #[prop(default)]
    pub bitrate: Prop<f64>,
    /// The section is open.
    #[prop(default)]
    pub expanded: Prop<bool>,
    /// Ruled or card section.
    #[prop(default)]
    pub variant: Prop<OutputSettingsVariant>,
}

/// The looks of [`OutputSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutputSettingsVariant {
    /// A ruled section.
    #[default]
    Rule,
    /// A card section.
    Card,
}

/// What a [`OutputSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OutputSettingsEvent {
    /// Another encoder was chosen.
    #[args(encoder)]
    Encoder(u32),
    /// The bitrate changed.
    #[args(kbps)]
    Bitrate(f64),
    /// The keyframe interval changed: 0 one second, 1 two, 2 four.
    #[args(seconds)]
    Keyframes(u32),
}

/// the encoder output in one section: the encoder, the bitrate, and the keyframe interval.
#[component]
pub fn OutputSettings(props: OutputSettingsProps, cx: Scope<OutputSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form_section().title(copy::OS_TITLE()).description(copy::OS_DESCRIPTION()).expanded(props.expanded).expand(copy::OS_EXPAND()).collapse(copy::OS_COLLAPSE())
                .variant(Prop::bind(move || match props.variant.get() { OutputSettingsVariant::Rule => FormSectionVariant::Rule, OutputSettingsVariant::Card => FormSectionVariant::Card }))
                .child(
                    dropdown_menu().label(copy::OS_ENCODER()).trigger(copy::OS_PICK()).checked(copy::OS_CHECKED()).items(props.encoders).size(Size::Small).on_change(move |i: &u32| cx.emit(OutputSettingsEvent::Encoder(*i)))
                )
                .child(
                    number_field().label(copy::OS_BITRATE()).value(props.bitrate).range(NumberRange::new(500.0, 50000.0, 500.0)).units(split(copy::OS_UNITS())).variant(NumberFieldVariant::Unit).size(Size::Small).on_change(move |v: &f64| cx.emit(OutputSettingsEvent::Bitrate(*v)))
                )
                .child(
                    segmented_control().label(copy::OS_KEYFRAMES()).items(split(copy::OS_INTERVALS())).value(1).size(Size::Small).on_change(move |i: &u32| cx.emit(OutputSettingsEvent::Keyframes(*i)))
                )
        })
    })
}
