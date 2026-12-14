//! 0714 ShipmentDocuments: the papers that travel with a shipment as a file list that opens each, a drop plate to add more and a key to download them all. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, DropzoneVariant, FileListVariant, StackVariant, button, dropzone, file_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShipmentDocuments`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShipmentDocumentsProps {
    /// The documents.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each one's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// When each was added.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// A table or compact list.
    #[prop(default)]
    pub variant: Prop<ShipmentDocumentsVariant>,
}

/// The looks of [`ShipmentDocuments`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShipmentDocumentsVariant {
    /// A table.
    #[default]
    Table,
    /// A compact list.
    Compact,
}

/// What a [`ShipmentDocuments`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShipmentDocumentsEvent {
    /// A document was opened.
    #[args(index)]
    Open(u32),
    /// Documents were dropped.
    #[args(files)]
    Add(Vec<String>),
    /// Downloading all was asked for.
    All,
}

/// the papers that travel with a shipment as a file list that opens each, a drop plate to add more and a key to download them all.
#[component]
pub fn ShipmentDocuments(props: ShipmentDocumentsProps, cx: Scope<ShipmentDocumentsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    file_list().label(copy::SD_LABEL()).files(props.files).sizes(props.sizes).modified(props.dates).labels(ely_nsh_base::copy::parts_n(copy::SD_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { ShipmentDocumentsVariant::Table => FileListVariant::Table, ShipmentDocumentsVariant::Compact => FileListVariant::Compact }))
                        .on_open(move |i: &u32| cx.emit(ShipmentDocumentsEvent::Open(*i)))
                )
                .child(
                    dropzone().label(copy::SD_DROP()).labels(split(copy::SD_DROP_WORDS())).accept(split(copy::SD_ACCEPT())).variant(DropzoneVariant::Strip)
                        .on_drop(move |v: &Vec<SharedString>| cx.emit(ShipmentDocumentsEvent::Add(v.iter().map(|s| s.to_string()).collect())))
                )
                .child(
                    button().label(copy::SD_ALL()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ShipmentDocumentsEvent::All))
                )
        })
    })
}
