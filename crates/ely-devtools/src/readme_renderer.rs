//! 1177 ReadmeRenderer: a README drawn as a page: the headings as a contents rail, then the text with headings, paragraphs, bullet lists and code blocks from its Markdown. (compose 82517136)

use ely_nsh_base::{CodeBlockVariant, HeadingVariant, Size, StackVariant, TableOfContentsVariant, code_block, heading, list, stack, table_of_contents, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReadmeRenderer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReadmeRendererProps {
    /// The README in Markdown: # and ## headings, - bullets, fenced code, paragraphs.
    #[prop(default)]
    pub source: Prop<SharedString>,
    /// A rail or numbered contents.
    #[prop(default)]
    pub variant: Prop<ReadmeRendererVariant>,
}

/// The looks of [`ReadmeRenderer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReadmeRendererVariant {
    /// A rail.
    #[default]
    Rail,
    /// Numbered.
    Numbered,
}

/// What a [`ReadmeRenderer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReadmeRendererEvent {
    /// A heading was chosen from the contents.
    #[args(heading)]
    Jump(u32),
}

/// a README drawn as a page: the headings as a contents rail, then the text with headings, paragraphs, bullet lists and code blocks from its Markdown.
#[component]
pub fn ReadmeRenderer(props: ReadmeRendererProps, cx: Scope<ReadmeRendererEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let blocks = move || props.source.with(|src| { let mut out: Vec<(u8, String)> = Vec::new(); let mut code: Option<String> = None;
                for l in src.lines() {
                    if l.starts_with("```") { match code.take() { Some(c) => out.push((3, c)), None => code = Some(String::new()) } continue }
                    if let Some(c) = code.as_mut() { if !c.is_empty() { c.push('\n') } c.push_str(l); continue }
                    if let Some(h) = l.strip_prefix("## ") { out.push((2, h.into())) } else if let Some(h) = l.strip_prefix("# ") { out.push((1, h.into())) }
                    else if let Some(x) = l.strip_prefix("- ") { match out.last_mut() { Some((4, last)) => { last.push('\n'); last.push_str(x) } _ => out.push((4, x.into())) } }
                    else if !l.trim().is_empty() { out.push((0, l.into())) }
                }
                out });
            let heads = move || blocks().into_iter().filter(|(k, _)| *k == 1 || *k == 2).collect::<Vec<_>>();
            let page = dynamic(move || stack().variant(StackVariant::Column).children(blocks().into_iter().map(|(k, t)| match k {
                1 | 2 => heading().text(SharedString::from(t)).variant(if k == 1 { HeadingVariant::Title } else { HeadingVariant::Section }).into_element(),
                3 => code_block().code(SharedString::from(t)).copy(copy::RR_COPY()).variant(CodeBlockVariant::Panel).into_element(),
                4 => list().label(copy::RR_LIST()).empty(copy::RR_LIST()).size(Size::Small).items(t.split('\n').map(|x| SharedString::from(x.to_string())).collect::<Vec<_>>()).into_element(),
                _ => text().text(SharedString::from(t)).into_element(),
            })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    table_of_contents().title(copy::RR_CONTENTS()).label(copy::RR_HERE()).current(Prop::bind(move || at.get()))
                        .headings(Prop::bind(move || heads().into_iter().map(|(_, t)| SharedString::from(t)).collect::<Vec<_>>()))
                        .levels(Prop::bind(move || heads().into_iter().map(|(k, _)| k as u32 - 1).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { ReadmeRendererVariant::Rail => TableOfContentsVariant::Rail, ReadmeRendererVariant::Numbered => TableOfContentsVariant::Numbered }))
                        .on_jump(move |i: &u32| { at.set(*i); cx.emit(ReadmeRendererEvent::Jump(*i)) })
                )
                .child(
                    page
                )
        })
    })
}
