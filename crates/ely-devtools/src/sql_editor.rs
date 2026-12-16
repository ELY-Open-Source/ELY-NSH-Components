//! 1224 SqlEditor: writing SQL: the connection in use, a menu of recent queries, a run key, the query in an editor, and a status strip with the connection and line count. (compose 82517136)

use ely_nsh_base::{ButtonVariant, CodeEditorVariant, DropdownMenuVariant, Size, StackVariant, button, code_editor, dropdown_menu, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SqlEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SqlEditorProps {
    /// The query to start from.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The database it runs on.
    #[prop(default)]
    pub connection: Prop<SharedString>,
    /// Recent queries, newest first.
    #[prop(default)]
    pub history: Prop<Vec<SharedString>>,
    /// Panel or bare editor.
    #[prop(default)]
    pub variant: Prop<SqlEditorVariant>,
}

/// The looks of [`SqlEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SqlEditorVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`SqlEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SqlEditorEvent {
    /// The query was run.
    #[args(query)]
    Run(String),
}

/// writing SQL: the connection in use, a menu of recent queries, a run key, the query in an editor, and a status strip with the connection and line count.
#[component]
pub fn SqlEditor(props: SqlEditorProps, cx: Scope<SqlEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let text = signal(props.value.get_untracked().to_string());
            effect(move || text.set(props.value.get().to_string()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::SQ_RECENT()).trigger(copy::SQ_RECENT()).items(props.history).value(u32::MAX).checked(copy::SQ_CHECKED()).variant(DropdownMenuVariant::Quiet).size(Size::Small)
                                .on_change(move |i: &u32| text.set(props.history.with(|h| h.get(*i as usize).map(|x| x.to_string()).unwrap_or_default())))
                        )
                        .child(
                            button().label(copy::SQ_RUN()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(SqlEditorEvent::Run(text.get())))
                        )
                )
                .child(
                    code_editor().label(copy::SQ_LABEL()).filename(copy::SQ_FILE()).labels(split(copy::SQ_EDITOR_WORDS())).value(Prop::bind(move || SharedString::from(text.get())))
                        .variant(Prop::bind(move || match props.variant.get() { SqlEditorVariant::Panel => CodeEditorVariant::Panel, SqlEditorVariant::Bare => CodeEditorVariant::Bare }))
                        .on_change(move |v: &String| text.set(v.clone()))
                )
                .child(
                    status_bar().label(copy::SQ_STATUS()).items(split(copy::SQ_ITEMS())).message("")
                        .values(Prop::bind(move || vec![props.connection.get(), SharedString::from(text.with(|t| t.lines().count()).to_string())]))
                )
        })
    })
}
