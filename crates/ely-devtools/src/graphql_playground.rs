//! 1221 GraphqlPlayground: trying GraphQL: a menu of saved operations, a run key that spins while it runs, the query in an editor, and the result as a JSON tree. (compose 849b3d11)

use ely_nsh_base::{DropdownMenuVariant, JsonViewerVariant, LoadingButtonVariant, Size, StackVariant, code_editor, dropdown_menu, json_viewer, loading_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GraphqlPlayground`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GraphqlPlaygroundProps {
    /// The saved operations.
    #[prop(default)]
    pub operations: Prop<Vec<SharedString>>,
    /// Each operation's query.
    #[prop(default)]
    pub queries: Prop<Vec<SharedString>>,
    /// The last result, as JSON.
    #[prop(default)]
    pub result: Prop<SharedString>,
    /// A query is running.
    #[prop(default)]
    pub running: Prop<bool>,
    /// A tree or text result.
    #[prop(default)]
    pub variant: Prop<GraphqlPlaygroundVariant>,
}

/// The looks of [`GraphqlPlayground`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GraphqlPlaygroundVariant {
    /// A tree.
    #[default]
    Tree,
    /// Text.
    Text,
}

/// What a [`GraphqlPlayground`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GraphqlPlaygroundEvent {
    /// The query was run.
    #[args(query)]
    Run(String),
}

/// trying GraphQL: a menu of saved operations, a run key that spins while it runs, the query in an editor, and the result as a JSON tree.
#[component]
pub fn GraphqlPlayground(props: GraphqlPlaygroundProps, cx: Scope<GraphqlPlaygroundEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let text = signal(props.queries.get_untracked().first().map(|q| q.to_string()).unwrap_or_default());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::GQ_SAVED()).items(props.operations).value(Prop::bind(move || at.get())).checked(copy::GQ_CHECKED()).variant(DropdownMenuVariant::Quiet).size(Size::Small)
                                .trigger(Prop::bind(move || props.operations.with(|o| o.get(at.get() as usize).cloned().unwrap_or_default())))
                                .on_change(move |i: &u32| { at.set(*i); text.set(props.queries.with(|q| q.get(*i as usize).map(|x| x.to_string()).unwrap_or_default())) })
                        )
                        .child(
                            loading_button().label(copy::GQ_RUN()).loading(props.running).variant(LoadingButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(GraphqlPlaygroundEvent::Run(text.get())))
                        )
                )
                .child(
                    code_editor().label(copy::GQ_QUERY()).filename(copy::GQ_FILE()).labels(split(copy::GQ_EDITOR_WORDS())).size(Size::Small).value(Prop::bind(move || SharedString::from(text.get()))).on_change(move |v: &String| text.set(v.clone()))
                )
                .child(
                    json_viewer().label(copy::GQ_RESULT()).source(props.result).expand(copy::GQ_EXPAND()).collapse(copy::GQ_COLLAPSE()).copy(copy::GQ_COPY()).copied(copy::GQ_COPIED())
                        .variant(Prop::bind(move || match props.variant.get() { GraphqlPlaygroundVariant::Tree => JsonViewerVariant::Tree, GraphqlPlaygroundVariant::Text => JsonViewerVariant::Text }))
                )
        })
    })
}
