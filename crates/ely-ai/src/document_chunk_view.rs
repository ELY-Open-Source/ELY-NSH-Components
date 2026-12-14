//! 2570 DocumentChunkView: a document as the chunks it was split into: the document and its chunk count, keys to page through the chunks, the chunk with a search term marked, and its tokens. (compose 56501100)

use ely_nsh_base::{HeadingVariant, HighlightVariant, MonoReadoutVariant, PaginationVariant, Size, StackVariant, heading, highlight, mono_readout, pagination, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DocumentChunkView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DocumentChunkViewProps {
    /// The document.
    #[prop(default)]
    pub document: Prop<SharedString>,
    /// Each chunk's text.
    #[prop(default)]
    pub chunks: Prop<Vec<SharedString>>,
    /// Each chunk's tokens.
    #[prop(default)]
    pub tokens: Prop<Vec<u32>>,
    /// A term to mark.
    #[prop(default)]
    pub query: Prop<SharedString>,
    /// A fill or an underline.
    #[prop(default)]
    pub variant: Prop<DocumentChunkViewVariant>,
}

/// The looks of [`DocumentChunkView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DocumentChunkViewVariant {
    /// A fill.
    #[default]
    Fill,
    /// An underline.
    Underline,
}

/// What a [`DocumentChunkView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DocumentChunkViewEvent {
    /// A chunk was shown.
    #[args(chunk)]
    Page(u32),
}

/// a document as the chunks it was split into: the document and its chunk count, keys to page through the chunks, the chunk with a search term marked, and its tokens.
#[component]
pub fn DocumentChunkView(props: DocumentChunkViewProps, cx: Scope<DocumentChunkViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let page = signal(1u32);
            let chunk = move || page.get().saturating_sub(1) as usize;
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.document).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::DC_COUNT().replace("{n}", &props.chunks.with(|c| c.len()).to_string()))))
                )
                .child(
                    pagination().page(Prop::bind(move || page.get())).total(Prop::bind(move || props.chunks.with(|c| c.len()) as u32)).label(copy::DC_PAGES()).previous(copy::DC_PREVIOUS()).next(copy::DC_NEXT()).page_label(copy::DC_PAGE()).ellipsis(copy::DC_ELLIPSIS())
                        .variant(PaginationVariant::Cells).on_change(move |p: &u32| { page.set(*p); cx.emit(DocumentChunkViewEvent::Page(*p)) })
                )
                .child(
                    highlight().query(props.query).text(Prop::bind(move || props.chunks.with(|c| c.get(chunk()).cloned().unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { DocumentChunkViewVariant::Fill => HighlightVariant::Fill, DocumentChunkViewVariant::Underline => HighlightVariant::Underline }))
                )
                .child(
                    mono_readout().label(copy::DC_TOKENS()).places(5u32).variant(MonoReadoutVariant::Frame).size(Size::Small)
                        .value(Prop::bind(move || SharedString::from(props.tokens.with(|t| t.get(chunk()).copied().unwrap_or(0)).to_string())))
                )
        })
    })
}
