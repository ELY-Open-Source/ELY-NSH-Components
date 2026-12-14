//! 2174 QuestFlowEditor: a quest's flow: its stages along a rail, the objectives of each with their reward edited in place, and keys to add a stage or test the quest. (compose d6285785)

use ely_nsh_base::{ButtonVariant, EditableTableEvent, EditableTableVariant, Size, StackVariant, TimelineVariant, button, editable_table, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuestFlowEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestFlowEditorProps {
    /// The quest's stages.
    #[prop(default)]
    pub stages: Prop<Vec<SharedString>>,
    /// What happens at each stage.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Each objective: name, stage, reward.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The stage being edited.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A grid or sheet.
    #[prop(default)]
    pub variant: Prop<QuestFlowEditorVariant>,
}

/// The looks of [`QuestFlowEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuestFlowEditorVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`QuestFlowEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestFlowEditorEvent {
    /// A stage was picked.
    #[args(stage)]
    Stage(u32),
    /// An objective cell changed.
    #[args(row, column, text)]
    Edit(u32, u32, String),
    /// Test was pressed.
    Test,
}

/// a quest's flow: its stages along a rail, the objectives of each with their reward edited in place, and keys to add a stage or test the quest.
#[component]
pub fn QuestFlowEditor(props: QuestFlowEditorProps, cx: Scope<QuestFlowEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    timeline().label(copy::QF_STAGES()).events(props.stages).details(props.notes).times(Prop::bind(move || props.stages.with(|s| (1..=s.len()).map(|n| SharedString::from(copy::QF_STAGE().replace("{n}", &n.to_string()))).collect::<Vec<_>>())))
                        .current(props.current).now(copy::QF_EDITING()).variant(TimelineVariant::Ledger).on_select(move |i: &u32| cx.emit(QuestFlowEditorEvent::Stage(*i)))
                )
                .child(
                    editable_table().label(copy::QF_OBJECTIVES()).columns(split(copy::QF_COLUMNS())).rows(props.rows).edit(copy::QF_EDIT()).invalid(copy::QF_INVALID())
                        .variant(Prop::bind(move || match props.variant.get() { QuestFlowEditorVariant::Grid => EditableTableVariant::Grid, QuestFlowEditorVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; cx.emit(QuestFlowEditorEvent::Edit(*r, *c, v.clone())) })
                )
                .child(
                    button().label(copy::QF_TEST()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(QuestFlowEditorEvent::Test))
                )
        })
    })
}
