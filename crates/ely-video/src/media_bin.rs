//! 1425 MediaBin: the project's media bin: the folder trail, the bins and clips in it with size, date and kind, and a key to import. (compose dd463052)

use ely_nsh_base::{ButtonVariant, FileBrowserVariant, Size, StackVariant, button, file_browser, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MediaBin`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MediaBinProps {
    /// The bins from the top down to the one shown.
    #[prop(default)]
    pub path: Prop<Vec<SharedString>>,
    /// The bins in the one shown.
    #[prop(default)]
    pub bins: Prop<Vec<SharedString>>,
    /// The clips: name, size in bytes, when it changed, kind.
    #[prop(default)]
    pub clips: Prop<Vec<Vec<SharedString>>>,
    /// A list or grid.
    #[prop(default)]
    pub variant: Prop<MediaBinVariant>,
}

/// The looks of [`MediaBin`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MediaBinVariant {
    /// A list.
    #[default]
    List,
    /// A grid.
    Grid,
}

/// What a [`MediaBin`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaBinEvent {
    /// A bin was opened.
    #[args(bin)]
    Enter(u32),
    /// A clip was opened.
    #[args(clip)]
    Open(u32),
    /// The trail was cut back.
    #[args(level)]
    Navigate(u32),
    /// Import was pressed.
    Import,
}

/// the project's media bin: the folder trail, the bins and clips in it with size, date and kind, and a key to import.
#[component]
pub fn MediaBin(props: MediaBinProps, cx: Scope<MediaBinEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    file_browser().label(copy::MB_LABEL()).path(props.path).folders(props.bins).rows(props.clips).labels(ely_nsh_base::copy::parts_n(copy::MB_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { MediaBinVariant::List => FileBrowserVariant::List, MediaBinVariant::Grid => FileBrowserVariant::Grid }))
                        .on_enter(move |i: &u32| cx.emit(MediaBinEvent::Enter(*i)))
                        .on_open(move |i: &u32| cx.emit(MediaBinEvent::Open(*i)))
                        .on_navigate(move |i: &u32| cx.emit(MediaBinEvent::Navigate(*i)))
                )
                .child(
                    button().label(copy::MB_IMPORT()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(MediaBinEvent::Import))
                )
        })
    })
}
