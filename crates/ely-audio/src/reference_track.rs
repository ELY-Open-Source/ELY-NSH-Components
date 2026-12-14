//! 1308 ReferenceTrack: a finished song to compare the mix against: the reference picker, A/B keys for the mix and the reference, the reference's waveform, and the loudness gap with a key to match it. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, TextVariant, WaveformVariant, button, dropdown_menu, segmented_control, stack, text, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReferenceTrack`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReferenceTrackProps {
    /// The reference songs.
    #[prop(default)]
    pub references: Prop<Vec<SharedString>>,
    /// The reference loaded.
    #[prop(default)]
    pub chosen: Prop<u32>,
    /// The reference's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The reference's length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// The reference minus the mix, in LU.
    #[prop(default)]
    pub gap: Prop<f32>,
    /// Paper or ink wave.
    #[prop(default)]
    pub variant: Prop<ReferenceTrackVariant>,
}

/// The looks of [`ReferenceTrack`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReferenceTrackVariant {
    /// A paper wave.
    #[default]
    Paper,
    /// An ink wave.
    Ink,
}

/// What a [`ReferenceTrack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReferenceTrackEvent {
    /// Another reference was loaded.
    #[args(reference)]
    Source(u32),
    /// The A/B key changed: 0 mix, 1 reference.
    #[args(side)]
    Listen(u32),
    /// Match loudness was pressed.
    Match,
}

/// a finished song to compare the mix against: the reference picker, A/B keys for the mix and the reference, the reference's waveform, and the loudness gap with a key to match it.
#[component]
pub fn ReferenceTrack(props: ReferenceTrackProps, cx: Scope<ReferenceTrackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let gap = move || SharedString::from(copy::RT_GAP().replace("{n}", &format!("{:+.1}", props.gap.get())));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::RT_REFERENCE()).trigger(copy::RT_PICK()).checked(copy::RT_CHECKED()).items(props.references).value(props.chosen).size(Size::Small).on_change(move |i: &u32| cx.emit(ReferenceTrackEvent::Source(*i)))
                        )
                        .child(
                            segmented_control().label(copy::RT_LISTEN()).items(split(copy::RT_SIDES())).size(Size::Small).on_change(move |i: &u32| cx.emit(ReferenceTrackEvent::Listen(*i)))
                        )
                )
                .child(
                    waveform().label(Prop::bind(move || props.references.with(|r| r.get(props.chosen.get() as usize).cloned().unwrap_or_default()))).peaks(props.peaks).duration(props.duration).labels(split(copy::RT_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ReferenceTrackVariant::Paper => WaveformVariant::Paper, ReferenceTrackVariant::Ink => WaveformVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().variant(TextVariant::Body).text(Prop::bind(gap))
                        )
                        .child(
                            button().label(copy::RT_MATCH()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ReferenceTrackEvent::Match))
                        )
                )
        })
    })
}
