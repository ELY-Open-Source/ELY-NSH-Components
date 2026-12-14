//! 2100 SubtitleSettings: subtitle settings: subtitles on or off, the text size, the backing's opacity, speaker names, and a live preview line. (compose d6285785)

use ely_nsh_base::{NumberRange, StackVariant, SubtitleTrackVariant, checkbox_group, segmented_control, slider, stack, subtitle_track};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SubtitleSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SubtitleSettingsProps {
    /// The text size: 0 small to 3 largest.
    #[prop(default)]
    pub scale: Prop<u32>,
    /// The backing's opacity, 0 to 100.
    #[prop(default)]
    pub backing: Prop<f64>,
    /// The options turned on.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The preview line.
    #[prop(default)]
    pub sample: Prop<SharedString>,
    /// An overlay or transcript preview.
    #[prop(default)]
    pub variant: Prop<SubtitleSettingsVariant>,
}

/// The looks of [`SubtitleSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SubtitleSettingsVariant {
    /// An overlay preview.
    #[default]
    Overlay,
    /// A transcript preview.
    Transcript,
}

/// What a [`SubtitleSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubtitleSettingsEvent {
    /// The text size changed.
    #[args(scale)]
    Scale(u32),
}

/// subtitle settings: subtitles on or off, the text size, the backing's opacity, speaker names, and a live preview line.
#[component]
pub fn SubtitleSettings(props: SubtitleSettingsProps, cx: Scope<SubtitleSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    subtitle_track().label(copy::SU_PREVIEW()).off(copy::SU_OFF()).tracks(split(copy::SU_TRACKS())).value(1u32).times(vec![0.0]).at(0.0)
                        .cues(Prop::bind(move || vec![props.sample.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { SubtitleSettingsVariant::Overlay => SubtitleTrackVariant::Overlay, SubtitleSettingsVariant::Transcript => SubtitleTrackVariant::Transcript }))
                )
                .child(
                    segmented_control().label(copy::SU_SIZE()).items(split(copy::SU_SIZES())).value(props.scale).on_change(move |i: &u32| cx.emit(SubtitleSettingsEvent::Scale(*i)))
                )
                .child(
                    slider().label(copy::SU_BACKING()).range(NumberRange::new(0.0, 100.0, 1.0)).format(copy::SU_PERCENT()).value(Prop::bind(move || vec![props.backing.get()]))
                )
                .child(
                    checkbox_group().label(copy::SU_OPTIONS()).items(split(copy::SU_OPTION_NAMES())).value(props.options)
                )
        })
    })
}
