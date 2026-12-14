//! 1958 ArticleBody: the story itself: its contents in a ruled column marking the part in view, and each part's heading and paragraphs. (compose 91068e5b)

use ely_nsh_base::{HeadingVariant, StackVariant, TableOfContentsVariant, TextVariant, heading, stack, table_of_contents, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArticleBody`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArticleBodyProps {
    /// Each part's heading.
    #[prop(default)]
    pub headings: Prop<Vec<SharedString>>,
    /// Each part's text.
    #[prop(default)]
    pub paragraphs: Prop<Vec<SharedString>>,
    /// The part in view.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A rail or numbered contents.
    #[prop(default)]
    pub variant: Prop<ArticleBodyVariant>,
}

/// The looks of [`ArticleBody`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArticleBodyVariant {
    /// A rail.
    #[default]
    Rail,
    /// Numbered.
    Numbered,
}

/// What a [`ArticleBody`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArticleBodyEvent {
    /// A part was chosen in the contents.
    #[args(part)]
    Jump(u32),
}

/// the story itself: its contents in a ruled column marking the part in view, and each part's heading and paragraphs.
#[component]
pub fn ArticleBody(props: ArticleBodyProps, cx: Scope<ArticleBodyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.current.get_untracked());
            effect(move || at.set(props.current.get()));
            let parts = dynamic(move || stack().variant(StackVariant::Column).children(props.headings.get().into_iter().enumerate().map(move |(i, h)|
                stack().variant(StackVariant::Column)
                  .child(heading().text(h).index(SharedString::from(format!("{:02}", i + 1))).variant(HeadingVariant::Section))
                  .child(text().text(props.paragraphs.with(|p| p.get(i).cloned().unwrap_or_default())).variant(TextVariant::Body)))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    table_of_contents().title(copy::AB_CONTENTS()).headings(props.headings).levels(Prop::bind(move || vec![0u32; props.headings.with(|h| h.len())])).current(Prop::bind(move || at.get())).label(copy::AB_HERE())
                        .variant(Prop::bind(move || match props.variant.get() { ArticleBodyVariant::Rail => TableOfContentsVariant::Rail, ArticleBodyVariant::Numbered => TableOfContentsVariant::Numbered }))
                        .on_jump(move |i: &u32| { at.set(*i); cx.emit(ArticleBodyEvent::Jump(*i)) })
                )
                .child(
                    parts
                )
        })
    })
}
