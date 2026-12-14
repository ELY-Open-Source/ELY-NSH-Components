//! 1391 Playhead: the playhead's own control: its timecode, a rail with the marks, and keys to step one frame back or on. (compose dd463052)

use ely_nsh_base::{MonoReadoutVariant, ScrubberVariant, Size, StackVariant, button_group, mono_readout, scrubber, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Playhead`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlayheadProps {
    /// The playhead in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The length in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// Frames per second.
    #[prop(default)]
    pub fps: Prop<f64>,
    /// The marks, in seconds.
    #[prop(default)]
    pub marks: Prop<Vec<f64>>,
    /// A plain rail or chapter rail.
    #[prop(default)]
    pub variant: Prop<PlayheadVariant>,
}

/// The looks of [`Playhead`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlayheadVariant {
    /// A plain rail.
    #[default]
    Rail,
    /// A rail cut at the marks.
    Chapters,
}

/// What a [`Playhead`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlayheadEvent {
    /// The playhead moved.
    #[args(seconds)]
    Seek(f64),
}

/// the playhead's own control: its timecode, a rail with the marks, and keys to step one frame back or on.
#[component]
pub fn Playhead(props: PlayheadProps, cx: Scope<PlayheadEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let head = signal(props.at.get_untracked());
            effect(move || head.set(props.at.get()));
            let rate = move || props.fps.get().max(1.0);
            let tc = move |t: f64| { let r = rate(); let f = (t * r).round() as u64; let r = r.round() as u64; format!("{:02}:{:02}:{:02}:{:02}", f / (r * 3600), f / (r * 60) % 60, f / r % 60, f % r) };
            let go = move |t: f64| { let t = t.clamp(0.0, props.duration.get()); head.set(t); cx.emit(PlayheadEvent::Seek(t)) };
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::PH_TIMECODE()).value(Prop::bind(move || SharedString::from(tc(head.get())))).places(11).variant(MonoReadoutVariant::Frame).size(Size::Small)
                )
                .child(
                    scrubber().label(copy::PH_RAIL()).value(Prop::bind(move || head.get())).duration(props.duration).marks(props.marks).buffer_label(copy::PH_LOADED())
                        .variant(Prop::bind(move || match props.variant.get() { PlayheadVariant::Rail => ScrubberVariant::Rail, PlayheadVariant::Chapters => ScrubberVariant::Chapters }))
                        .on_seek(move |s: &f64| go(*s))
                )
                .child(
                    button_group().label(copy::PH_STEP()).items(split(copy::PH_KEYS())).size(Size::Small).on_press(move |k: &u32| go(head.get() + if *k == 0 { -1.0 } else { 1.0 } / rate()))
                )
        })
    })
}
