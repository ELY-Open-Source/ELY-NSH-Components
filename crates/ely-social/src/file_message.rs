//! 1850 FileMessage: a file sent in a chat: its plate with name, kind and size, a download bar while it comes in, and the sender's line under it. (compose 514165b9)

use ely_nsh_base::{FileCardVariant, ProgressBarVariant, Size, StackVariant, file_card, progress_bar, spacer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FileMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FileMessageProps {
    /// The file's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// What kind of file it is.
    #[prop(default)]
    pub kind: Prop<SharedString>,
    /// Its size in bytes.
    #[prop(default)]
    pub bytes: Prop<f64>,
    /// How much has downloaded, 0 to 1; 1 hides the bar.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// Who sent it, with the time.
    #[prop(default)]
    pub sender: Prop<SharedString>,
    /// A tile or a row.
    #[prop(default)]
    pub variant: Prop<FileMessageVariant>,
}

/// The looks of [`FileMessage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FileMessageVariant {
    /// A row.
    #[default]
    Row,
    /// A tile.
    Tile,
}

/// What a [`FileMessage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileMessageEvent {
    /// The file was opened.
    Open,
    /// The download key was pressed.
    Download,
}

/// a file sent in a chat: its plate with name, kind and size, a download bar while it comes in, and the sender's line under it.
#[component]
pub fn FileMessage(props: FileMessageProps, cx: Scope<FileMessageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = dynamic(move || if props.progress.get() < 1.0 { progress_bar().label(copy::FM_PROGRESS()).value(props.progress.get()).format(copy::FM_FORMAT()).variant(ProgressBarVariant::Scan).size(Size::Small).into_element() } else { spacer().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    file_card().name(props.name).kind(props.kind).bytes(props.bytes).modified(props.sender)
                        .labels(vec![SharedString::from(copy::FM_OPEN()), SharedString::from(copy::FM_DOWNLOAD()), SharedString::from(copy::FM_REMOVE()), SharedString::from(copy::FM_UNITS())])
                        .variant(Prop::bind(move || match props.variant.get() { FileMessageVariant::Row => FileCardVariant::Row, FileMessageVariant::Tile => FileCardVariant::Tile }))
                        .on_open(move || cx.emit(FileMessageEvent::Open))
                        .on_download(move || cx.emit(FileMessageEvent::Download))
                )
                .child(
                    shown
                )
        })
    })
}
