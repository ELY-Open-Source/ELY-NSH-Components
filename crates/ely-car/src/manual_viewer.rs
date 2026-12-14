//! 1725 ManualViewer: the owner's manual: its chapters down a ruled column, the one open marked, and the pages to read through. (compose eaaaed5c)

use ely_nsh_base::{PdfViewerVariant, StackVariant, TableOfContentsVariant, pdf_viewer, stack, table_of_contents};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ManualViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ManualViewerProps {
    /// The chapter headings.
    #[prop(default)]
    pub chapters: Prop<Vec<SharedString>>,
    /// Each heading's depth, 0 for the top.
    #[prop(default)]
    pub levels: Prop<Vec<u32>>,
    /// The page images.
    #[prop(default)]
    pub pages: Prop<Vec<SharedString>>,
    /// The page shown.
    #[prop(default)]
    pub page: Prop<u32>,
    /// Scrolling or single pages.
    #[prop(default)]
    pub variant: Prop<ManualViewerVariant>,
}

/// The looks of [`ManualViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ManualViewerVariant {
    /// Scrolling pages.
    #[default]
    Scroll,
    /// One page at a time.
    Single,
}

/// What a [`ManualViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ManualViewerEvent {
    /// A chapter was picked.
    #[args(chapter)]
    Jump(u32),
    /// Another page was shown.
    #[args(page)]
    Page(u32),
}

/// the owner's manual: its chapters down a ruled column, the one open marked, and the pages to read through.
#[component]
pub fn ManualViewer(props: ManualViewerProps, cx: Scope<ManualViewerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    table_of_contents().title(copy::MW_TITLE()).headings(props.chapters).levels(props.levels).label(copy::MW_HERE()).variant(TableOfContentsVariant::Numbered)
                        .on_jump(move |i: &u32| cx.emit(ManualViewerEvent::Jump(*i)))
                )
                .child(
                    pdf_viewer().label(copy::MW_PAGES()).pages(props.pages).value(props.page).ratio(0.71).labels(split(copy::MW_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { ManualViewerVariant::Scroll => PdfViewerVariant::Scroll, ManualViewerVariant::Single => PdfViewerVariant::Single }))
                        .on_page(move |p: &u32| cx.emit(ManualViewerEvent::Page(*p)))
                )
        })
    })
}
