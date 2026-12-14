//! 0655 InvoiceDownload: an order's invoices as a file list, downloaded as PDF or CSV picked on a segment. (compose bb3b4726)

use ely_nsh_base::{FileListVariant, PanelVariant, Size, file_list, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InvoiceDownload`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InvoiceDownloadProps {
    /// The invoices.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each invoice's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// When each was issued.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// A table or compact list.
    #[prop(default)]
    pub variant: Prop<InvoiceDownloadVariant>,
}

/// The looks of [`InvoiceDownload`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InvoiceDownloadVariant {
    /// A table.
    #[default]
    Table,
    /// A compact list.
    Compact,
}

/// What a [`InvoiceDownload`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InvoiceDownloadEvent {
    /// An invoice was downloaded in a format.
    #[args(invoice, format)]
    Download(u32, u32),
}

/// an order's invoices as a file list, downloaded as PDF or CSV picked on a segment.
#[component]
pub fn InvoiceDownload(props: InvoiceDownloadProps, cx: Scope<InvoiceDownloadEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let format = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::IV_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::IV_FORMAT()).items(split(copy::IV_FORMATS())).value(Prop::bind(move || format.get())).size(Size::Small).on_change(move |i: &u32| format.set(*i))
                )
                .child(
                    file_list().label(copy::IV_TITLE()).files(props.files).sizes(props.sizes).modified(props.dates).labels(ely_nsh_base::copy::parts_n(copy::IV_LABELS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { InvoiceDownloadVariant::Table => FileListVariant::Table, InvoiceDownloadVariant::Compact => FileListVariant::Compact }))
                        .on_open(move |i: &u32| cx.emit(InvoiceDownloadEvent::Download(*i, format.get())))
                )
        })
    })
}
