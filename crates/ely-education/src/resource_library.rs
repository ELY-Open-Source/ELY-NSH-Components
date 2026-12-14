//! 1000 ResourceLibrary: a department's teaching files: the folder path, its folders and files with size, date and kind as a list or grid, and a key to upload into the folder shown. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, FileBrowserVariant, HeadingVariant, Size, StackVariant, button, file_browser, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ResourceLibrary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResourceLibraryProps {
    /// The folders from the top down to the one shown.
    #[prop(default)]
    pub path: Prop<Vec<SharedString>>,
    /// The folders in it.
    #[prop(default)]
    pub folders: Prop<Vec<SharedString>>,
    /// The files in it: name, size in bytes, changed, kind.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// List or grid.
    #[prop(default)]
    pub variant: Prop<ResourceLibraryVariant>,
}

/// The looks of [`ResourceLibrary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResourceLibraryVariant {
    /// A list.
    #[default]
    List,
    /// A grid.
    Grid,
}

/// What a [`ResourceLibrary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResourceLibraryEvent {
    /// A folder was opened.
    #[args(folder)]
    Enter(u32),
    /// A file was opened.
    #[args(file)]
    Open(u32),
    /// A folder higher up was opened.
    #[args(level)]
    Up(u32),
    /// Uploading was asked for.
    Upload,
}

/// a department's teaching files: the folder path, its folders and files with size, date and kind as a list or grid, and a key to upload into the folder shown.
#[component]
pub fn ResourceLibrary(props: ResourceLibraryProps, cx: Scope<ResourceLibraryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::RL_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::RL_UPLOAD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ResourceLibraryEvent::Upload))
                        )
                )
                .child(
                    file_browser().label(copy::RL_LABEL()).path(props.path).folders(props.folders).rows(props.rows).labels(ely_nsh_base::copy::parts_n(copy::RL_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { ResourceLibraryVariant::List => FileBrowserVariant::List, ResourceLibraryVariant::Grid => FileBrowserVariant::Grid }))
                        .on_enter(move |i: &u32| cx.emit(ResourceLibraryEvent::Enter(*i)))
                        .on_open(move |i: &u32| cx.emit(ResourceLibraryEvent::Open(*i)))
                        .on_navigate(move |i: &u32| cx.emit(ResourceLibraryEvent::Up(*i)))
                )
        })
    })
}
