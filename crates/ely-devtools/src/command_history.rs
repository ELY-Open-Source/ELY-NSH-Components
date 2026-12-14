//! 1268 CommandHistory: commands run before: a find field, the commands as a table of command, exit code, time taken and when, and keys to copy or run again the chosen one. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, CopyButtonVariant, DataTableVariant, SearchFieldVariant, Size, StackVariant, button, copy_button, data_table, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommandHistory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommandHistoryProps {
    /// The commands, newest first.
    #[prop(default)]
    pub commands: Prop<Vec<SharedString>>,
    /// Each one's exit code.
    #[prop(default)]
    pub codes: Prop<Vec<i32>>,
    /// How long each took.
    #[prop(default)]
    pub durations: Prop<Vec<SharedString>>,
    /// When each ran.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<CommandHistoryVariant>,
}

/// The looks of [`CommandHistory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommandHistoryVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`CommandHistory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandHistoryEvent {
    /// A command was run again.
    #[args(command)]
    Run(u32),
}

/// commands run before: a find field, the commands as a table of command, exit code, time taken and when, and keys to copy or run again the chosen one.
#[component]
pub fn CommandHistory(props: CommandHistoryProps, cx: Scope<CommandHistoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let at = signal(None::<usize>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.commands.with(|c| (0..c.len()).filter(|i| query.with(|q| c[*i].contains(q.as_str()))).collect::<Vec<_>>());
            let chosen = move || at.get().or_else(|| keep().first().copied());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::CH_FIND()).placeholder(copy::CH_FIND_HINT()).clear(copy::CH_CLEAR()).size(Size::Small).variant(SearchFieldVariant::Quiet).on_change(move |v: &String| { query.set(v.clone()); at.set(None) })
                )
                .child(
                    data_table().label(copy::CH_LABEL()).columns(split(copy::CH_COLUMNS())).empty(copy::CH_EMPTY()).sort(copy::CH_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.commands.with(|c| props.codes.with(|e| props.durations.with(|d| props.times.with(|t| keep().into_iter().map(|i| vec![c[i].clone(), SharedString::from(e.get(i).copied().unwrap_or(0).to_string()), d.get(i).cloned().unwrap_or_default(), t.get(i).cloned().unwrap_or_default()]).collect::<Vec<_>>()))))))
                        .variant(Prop::bind(move || match props.variant.get() { CommandHistoryVariant::Outline => DataTableVariant::Outline, CommandHistoryVariant::Striped => DataTableVariant::Striped, CommandHistoryVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| at.set(keep().get(*i as usize).copied()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            copy_button().label(copy::CH_COPY()).variant(CopyButtonVariant::Outline).size(Size::Small).value(Prop::bind(move || props.commands.with(|c| chosen().and_then(|i| c.get(i).cloned()).unwrap_or_default())))
                        )
                        .child(
                            button().label(copy::CH_RUN()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || { if let Some(i) = chosen() { cx.emit(CommandHistoryEvent::Run(i as u32)) } })
                        )
                )
        })
    })
}
