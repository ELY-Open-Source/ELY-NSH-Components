//! 2426 PolicyArticle: a policy document: its title and number, who issued it and when, its contents to jump through, and the section in view. (compose 5fb7f096)

use ely_nsh_base::{DescriptionListVariant, HeadingVariant, PanelVariant, StackVariant, TableOfContentsVariant, TextVariant, description_list, heading, panel, stack, table_of_contents, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PolicyArticle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PolicyArticleProps {
    /// The title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The document number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// Issuer, issued, effective.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// The section headings.
    #[prop(default)]
    pub headings: Prop<Vec<SharedString>>,
    /// Each section's text.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// A rail or numbered contents.
    #[prop(default)]
    pub variant: Prop<PolicyArticleVariant>,
}

/// The looks of [`PolicyArticle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PolicyArticleVariant {
    /// A rail.
    #[default]
    Rail,
    /// Numbered.
    Numbered,
}

/// What a [`PolicyArticle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PolicyArticleEvent {
    /// A section was opened.
    #[args(section)]
    Jump(u32),
}

/// a policy document: its title and number, who issued it and when, its contents to jump through, and the section in view.
#[component]
pub fn PolicyArticle(props: PolicyArticleProps, cx: Scope<PolicyArticleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let cell = |v: &Vec<SharedString>, i: u32| v.get(i as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).index(props.number).variant(HeadingVariant::Title)
                )
                .child(
                    description_list().title(copy::PA_FACTS()).terms(split(copy::PA_TERMS())).details(props.facts).variant(DescriptionListVariant::Cells)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            table_of_contents().title(copy::PA_CONTENTS()).headings(props.headings).levels(Prop::bind(move || vec![0; props.headings.with(|h| h.len())])).current(Prop::bind(move || at.get())).label(copy::PA_HERE())
                                .variant(Prop::bind(move || match props.variant.get() { PolicyArticleVariant::Rail => TableOfContentsVariant::Rail, PolicyArticleVariant::Numbered => TableOfContentsVariant::Numbered }))
                                .on_jump(move |i: &u32| { at.set(*i); cx.emit(PolicyArticleEvent::Jump(*i)) })
                        )
                        .child(
                            panel().title(Prop::bind(move || props.headings.with(|h| cell(h, at.get())))).variant(PanelVariant::Inset)
                                .child(
                                    text().text(Prop::bind(move || props.sections.with(|s| cell(s, at.get())))).variant(TextVariant::Body)
                                )
                        )
                )
        })
    })
}
