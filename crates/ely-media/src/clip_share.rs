//! 2004 ClipShare: sharing a moment: the waveform where a drag marks the clip, the clip's start and length, and a share key opening where to send it. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CaptionVariant, ShareSheetVariant, Size, StackVariant, WaveformEvent, WaveformVariant, button, caption, share_sheet, stack, waveform};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClipShare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClipShareProps {
    /// The waveform, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The episode's length, in seconds.
    #[prop(default)]
    pub length: Prop<f32>,
    /// The link to the clip.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// Paper or ink.
    #[prop(default)]
    pub variant: Prop<ClipShareVariant>,
}

/// The looks of [`ClipShare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClipShareVariant {
    /// Paper.
    #[default]
    Paper,
    /// Ink.
    Ink,
}

/// What a [`ClipShare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClipShareEvent {
    /// The clip was marked.
    #[args(start, end)]
    Clip(f32, f32),
    /// The clip was sent.
    #[args(target)]
    Share(u32),
}

/// sharing a moment: the waveform where a drag marks the clip, the clip's start and length, and a share key opening where to send it.
#[component]
pub fn ClipShare(props: ClipShareProps, cx: Scope<ClipShareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal((0.0f32, 30.0f32));
            let open = signal(false);
            let stamp = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
            stack().variant(StackVariant::Column)
                .child(
                    waveform().label(copy::CS_WAVE()).peaks(props.peaks).duration(props.length).labels(split(copy::CS_WAVE_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ClipShareVariant::Paper => WaveformVariant::Paper, ClipShareVariant::Ink => WaveformVariant::Ink }))
                        .on_select(move |e: &WaveformEvent| if let WaveformEvent::Select(a, b) = e { span.set((*a, *b)); cx.emit(ClipShareEvent::Clip(*a, *b)) })
                )
                .child(
                    caption().variant(CaptionVariant::Note)
                        .text(Prop::bind(move || { let (a, b) = span.get(); SharedString::from(copy::CS_SPAN().replace("{start}", &stamp(a)).replace("{length}", &stamp((b - a).max(0.0)))) }))
                )
                .child(
                    button().label(copy::CS_SHARE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || open.set(true))
                )
                .child(
                    share_sheet().title(copy::CS_TITLE()).open(Prop::bind(move || open.get())).targets(split(copy::CS_TARGETS())).link(props.link).labels(split(copy::CS_SHEET_WORDS())).variant(ShareSheetVariant::Sheet)
                        .on_share(move |i: &u32| cx.emit(ClipShareEvent::Share(*i)))
                        .on_close(move || open.set(false))
                )
        })
    })
}
