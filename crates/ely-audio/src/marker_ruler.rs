//! 1278 MarkerRuler: named markers on the song's time ruler: the ruler with a tick per marker, the marker list, and a key to drop a marker at the playhead. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, ListVariant, ScrubberVariant, Size, StackVariant, button, list, scrubber, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MarkerRuler`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MarkerRulerProps {
    /// The marker names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each marker's time in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// The song length in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// The playhead in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// Rail or chapter ruler.
    #[prop(default)]
    pub variant: Prop<MarkerRulerVariant>,
}

/// The looks of [`MarkerRuler`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MarkerRulerVariant {
    /// Named chapters on the rail.
    #[default]
    Chapters,
    /// A plain rail.
    Rail,
}

/// What a [`MarkerRuler`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarkerRulerEvent {
    /// The playhead moved.
    #[args(seconds)]
    Seek(f64),
    /// A marker was chosen.
    #[args(marker)]
    Jump(u32),
    /// A marker was dropped at the playhead.
    #[args(seconds)]
    Add(f64),
}

/// named markers on the song's time ruler: the ruler with a tick per marker, the marker list, and a key to drop a marker at the playhead.
#[component]
pub fn MarkerRuler(props: MarkerRulerProps, cx: Scope<MarkerRulerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let head = signal(props.at.get_untracked());
            effect(move || head.set(props.at.get()));
            stack().variant(StackVariant::Column)
                .child(
                    scrubber().label(copy::MR_RULER()).value(Prop::bind(move || head.get())).duration(props.duration).marks(props.times).chapters(props.names).buffer_label(copy::MR_LOADED())
                        .variant(Prop::bind(move || match props.variant.get() { MarkerRulerVariant::Chapters => ScrubberVariant::Chapters, MarkerRulerVariant::Rail => ScrubberVariant::Rail }))
                        .on_seek(move |s: &f64| { head.set(*s); cx.emit(MarkerRulerEvent::Seek(*s)) })
                )
                .child(
                    list().label(copy::MR_LIST()).items(props.names).empty(copy::MR_EMPTY()).variant(ListVariant::Index).size(Size::Small)
                        .on_select(move |i: &u32| { if let Some(t) = props.times.with(|t| t.get(*i as usize).copied()) { head.set(t) } cx.emit(MarkerRulerEvent::Jump(*i)) })
                )
                .child(
                    button().label(copy::MR_ADD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(MarkerRulerEvent::Add(head.get())))
                )
        })
    })
}
