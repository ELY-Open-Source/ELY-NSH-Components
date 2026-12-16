//! 1220 OpenApiDocs: reference docs for an API: the endpoints grouped by tag in a side bar, and the chosen endpoint's method and path, summary and an example response. (compose 82517136)

use ely_nsh_base::{CodeBlockVariant, HeadingVariant, SideBarVariant, StackVariant, code_block, heading, side_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OpenApiDocs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OpenApiDocsProps {
    /// The tags.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// Each endpoint, as method and path.
    #[prop(default)]
    pub endpoints: Prop<Vec<SharedString>>,
    /// Each endpoint's tag.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// What each endpoint does.
    #[prop(default)]
    pub summaries: Prop<Vec<SharedString>>,
    /// An example response for each.
    #[prop(default)]
    pub examples: Prop<Vec<SharedString>>,
    /// Panel or ink side bar.
    #[prop(default)]
    pub variant: Prop<OpenApiDocsVariant>,
}

/// The looks of [`OpenApiDocs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OpenApiDocsVariant {
    /// A panel.
    #[default]
    Panel,
    /// Ink.
    Ink,
}

/// What a [`OpenApiDocs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OpenApiDocsEvent {
    /// An endpoint was opened.
    #[args(endpoint)]
    Select(u32),
}

/// reference docs for an API: the endpoints grouped by tag in a side bar, and the chosen endpoint's method and path, summary and an example response.
#[component]
pub fn OpenApiDocs(props: OpenApiDocsProps, cx: Scope<OpenApiDocsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = move |v: &Vec<SharedString>| v.get(at.get() as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Row)
                .child(
                    side_bar().label(copy::OD_LABEL()).sections(props.tags).items(props.endpoints).members(props.members).current(Prop::bind(move || at.get())).toggle(split(copy::OD_TOGGLE())).footer(copy::OD_FOOTER())
                        .variant(Prop::bind(move || match props.variant.get() { OpenApiDocsVariant::Panel => SideBarVariant::Panel, OpenApiDocsVariant::Ink => SideBarVariant::Ink }))
                        .on_navigate(move |i: &u32| { at.set(*i); cx.emit(OpenApiDocsEvent::Select(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            heading().text(Prop::bind(move || props.endpoints.with(pick))).variant(HeadingVariant::Title)
                        )
                        .child(
                            text().text(Prop::bind(move || props.summaries.with(pick)))
                        )
                        .child(
                            code_block().title(copy::OD_EXAMPLE()).copy(copy::OD_COPY()).code(Prop::bind(move || props.examples.with(pick))).variant(CodeBlockVariant::Panel)
                        )
                )
        })
    })
}
