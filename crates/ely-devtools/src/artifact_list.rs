//! 1183 ArtifactList: what a run produced: the files with size and age, keys to download or delete each, how long they are kept, and a key to download them all. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, FileListVariant, Size, StackVariant, TextVariant, button, file_list, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArtifactList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArtifactListProps {
    /// The artifacts.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each one's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// When each was made.
    #[prop(default)]
    pub ages: Prop<Vec<SharedString>>,
    /// How many days they are kept.
    #[prop(default)]
    pub days: Prop<u32>,
    /// A table or compact rows.
    #[prop(default)]
    pub variant: Prop<ArtifactListVariant>,
}

/// The looks of [`ArtifactList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArtifactListVariant {
    /// A table.
    #[default]
    Table,
    /// Compact rows.
    Compact,
}

/// What a [`ArtifactList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArtifactListEvent {
    /// A file was asked for.
    #[args(file)]
    Download(u32),
    /// A file was deleted.
    #[args(file)]
    Delete(u32),
    /// Every file was asked for.
    All,
}

/// what a run produced: the files with size and age, keys to download or delete each, how long they are kept, and a key to download them all.
#[component]
pub fn ArtifactList(props: ArtifactListProps, cx: Scope<ArtifactListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    file_list().label(copy::AF_LABEL()).files(props.files).sizes(props.sizes).modified(props.ages).labels(ely_nsh_base::copy::parts_n(copy::AF_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { ArtifactListVariant::Table => FileListVariant::Table, ArtifactListVariant::Compact => FileListVariant::Compact }))
                        .on_open(move |i: &u32| cx.emit(ArtifactListEvent::Download(*i)))
                        .on_remove(move |i: &u32| cx.emit(ArtifactListEvent::Delete(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::AF_KEPT().replace("{n}", &props.days.get().to_string()))))
                        )
                        .child(
                            button().label(copy::AF_ALL()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ArtifactListEvent::All))
                        )
                )
        })
    })
}
