//! 1963 RelatedArticles: more on the same story: a numbered list of headlines with their section and age. (compose 91068e5b)

use ely_nsh_base::{HeadingVariant, ListVariant, StackVariant, heading, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RelatedArticles`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RelatedArticlesProps {
    /// The headlines.
    #[prop(default)]
    pub headlines: Prop<Vec<SharedString>>,
    /// Each one's section and age.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<RelatedArticlesVariant>,
}

/// The looks of [`RelatedArticles`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RelatedArticlesVariant {
    /// An index.
    #[default]
    Index,
    /// Rows.
    Rows,
}

/// What a [`RelatedArticles`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RelatedArticlesEvent {
    /// A story was opened.
    #[args(story)]
    Open(u32),
}

/// more on the same story: a numbered list of headlines with their section and age.
#[component]
pub fn RelatedArticles(props: RelatedArticlesProps, cx: Scope<RelatedArticlesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::RA_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    list().label(copy::RA_TITLE()).items(props.headlines).descriptions(props.details).empty(copy::RA_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { RelatedArticlesVariant::Index => ListVariant::Index, RelatedArticlesVariant::Rows => ListVariant::Rows }))
                        .on_select(move |i: &u32| cx.emit(RelatedArticlesEvent::Open(*i)))
                )
        })
    })
}
