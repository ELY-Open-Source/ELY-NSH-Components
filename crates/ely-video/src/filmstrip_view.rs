//! 1435 FilmstripView: the clips one after another as a filmstrip, with the clip on show and its place in the strip. (compose dd463052)

use ely_nsh_base::{CarouselVariant, MonoReadoutVariant, Size, StackVariant, carousel, mono_readout, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FilmstripView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FilmstripViewProps {
    /// Each clip's poster frame.
    #[prop(default)]
    pub pictures: Prop<Vec<SharedString>>,
    /// The clip names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The clip on show.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Full or peeking slides.
    #[prop(default)]
    pub variant: Prop<FilmstripViewVariant>,
}

/// The looks of [`FilmstripView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FilmstripViewVariant {
    /// Full slides.
    #[default]
    Full,
    /// Slides that peek at the next.
    Peek,
}

/// What a [`FilmstripView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilmstripViewEvent {
    /// Another clip came up.
    #[args(clip)]
    Change(u32),
}

/// the clips one after another as a filmstrip, with the clip on show and its place in the strip.
#[component]
pub fn FilmstripView(props: FilmstripViewProps, cx: Scope<FilmstripViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.current.get_untracked());
            effect(move || at.set(props.current.get()));
            stack().variant(StackVariant::Column)
                .child(
                    carousel().label(copy::FV_LABEL()).images(props.pictures).captions(props.names).value(Prop::bind(move || at.get())).labels(split(copy::FV_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { FilmstripViewVariant::Full => CarouselVariant::Full, FilmstripViewVariant::Peek => CarouselVariant::Peek }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(FilmstripViewEvent::Change(*i)) })
                )
                .child(
                    mono_readout().label(copy::FV_PLACE()).value(Prop::bind(move || SharedString::from(format!("{}/{}", at.get() + 1, props.names.with(|n| n.len()))))).places(7).variant(MonoReadoutVariant::Frame).size(Size::Small)
                )
        })
    })
}
