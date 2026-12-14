//! 1980 UpNextList: the queue after this video: an autoplay switch over the list, the playing one ruled vermilion with bouncing bars. (compose 91068e5b)

use ely_nsh_base::{PlaylistVariant, Size, StackVariant, SwitchVariant, playlist, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UpNextList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UpNextListProps {
    /// The videos.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each one's length.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// The one playing.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Autoplay is on.
    #[prop(default)]
    pub autoplay: Prop<bool>,
    /// Ruled or blocks.
    #[prop(default)]
    pub variant: Prop<UpNextListVariant>,
}

/// The looks of [`UpNextList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UpNextListVariant {
    /// Ruled.
    #[default]
    Ruled,
    /// Blocks.
    Blocks,
}

/// What a [`UpNextList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UpNextListEvent {
    /// A video was chosen.
    #[args(video)]
    Select(u32),
    /// Autoplay changed.
    #[args(on)]
    Autoplay(bool),
}

/// the queue after this video: an autoplay switch over the list, the playing one ruled vermilion with bouncing bars.
#[component]
pub fn UpNextList(props: UpNextListProps, cx: Scope<UpNextListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.current.get_untracked());
            effect(move || at.set(props.current.get()));
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::UN_AUTOPLAY()).on(copy::UN_ON()).off(copy::UN_OFF()).checked(props.autoplay).variant(SwitchVariant::Dot).size(Size::Small)
                        .on_change(move |v: &bool| cx.emit(UpNextListEvent::Autoplay(*v)))
                )
                .child(
                    playlist().label(copy::UN_LABEL()).tracks(props.titles).durations(props.lengths).value(Prop::bind(move || at.get())).playing(true).count(copy::UN_COUNT()).current_label(copy::UN_PLAYING())
                        .variant(Prop::bind(move || match props.variant.get() { UpNextListVariant::Ruled => PlaylistVariant::Ruled, UpNextListVariant::Blocks => PlaylistVariant::Blocks }))
                        .on_select(move |i: &u32| { at.set(*i); cx.emit(UpNextListEvent::Select(*i)) })
                )
        })
    })
}
