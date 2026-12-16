//! 0486 StatementViewer: a month's statement: the month picked above, its pages read in place, the file downloaded with one key. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, PanelVariant, PdfViewerVariant, button, month_picker, panel, pdf_viewer};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StatementViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StatementViewerProps {
    /// The statement's month, `2026-04`.
    #[prop(default)]
    pub month: Prop<SharedString>,
    /// Each page as a picture.
    #[prop(default)]
    pub pages: Prop<Vec<SharedString>>,
    /// Scrolled or one page at a time.
    #[prop(default)]
    pub variant: Prop<StatementViewerVariant>,
}

/// The looks of [`StatementViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StatementViewerVariant {
    /// Pages in a column.
    #[default]
    Scroll,
    /// One page at a time.
    Single,
}

/// What a [`StatementViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StatementViewerEvent {
    /// Another month was picked.
    #[args(month)]
    Month(String),
    /// The file was asked for.
    Download,
}

/// a month's statement: the month picked above, its pages read in place, the file downloaded with one key.
#[component]
pub fn StatementViewer(props: StatementViewerProps, cx: Scope<StatementViewerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::SV_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    month_picker().label(copy::SV_MONTH()).value(props.month).months(split(copy::SV_MONTHS())).controls(split(copy::SV_CONTROLS()))
                        .on_change(move |m: &String| cx.emit(StatementViewerEvent::Month(m.clone())))
                )
                .child(
                    button().label(copy::SV_DOWNLOAD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(StatementViewerEvent::Download))
                )
                .child(
                    pdf_viewer().label(copy::SV_DOCUMENT()).pages(props.pages).ratio(0.77).labels(split(copy::SV_VIEWER()))
                        .variant(Prop::bind(move || match props.variant.get() { StatementViewerVariant::Scroll => PdfViewerVariant::Scroll, StatementViewerVariant::Single => PdfViewerVariant::Single }))
                )
        })
    })
}
