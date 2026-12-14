//! 0733 TaskQueue: the floor's open tasks as a table narrowed by kind on a strip, each with its zone and due time; the next one taken with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, DataTableVariant, StackVariant, button, data_table, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TaskQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TaskQueueProps {
    /// Each task: task, zone, due.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each task's kind: 1 pick, 2 putaway, 3 count, 4 replenish.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// Outlined or striped table.
    #[prop(default)]
    pub variant: Prop<TaskQueueVariant>,
}

/// The looks of [`TaskQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TaskQueueVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`TaskQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TaskQueueEvent {
    /// A task was opened.
    #[args(task)]
    Open(u32),
    /// The next task was taken.
    Next,
}

/// the floor's open tasks as a table narrowed by kind on a strip, each with its zone and due time; the next one taken with a key.
#[component]
pub fn TaskQueue(props: TaskQueueProps, cx: Scope<TaskQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || props.kinds.with(|k| (0..props.rows.with(|r| r.len())).filter(|&i| kind.get() == 0 || k.get(i).copied() == Some(kind.get())).collect::<Vec<_>>());
            let counts = move || { let k = props.kinds.get(); (0..5u32).map(|n| SharedString::from(k.iter().filter(|&&x| n == 0 || x == n).count().to_string())).collect::<Vec<_>>() };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::TQ_KINDS()).items(split(copy::TQ_KIND_NAMES())).counts(Prop::bind(counts)).current(Prop::bind(move || kind.get())).on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    data_table().label(copy::TQ_LABEL()).columns(split(copy::TQ_COLUMNS())).empty(copy::TQ_EMPTY())
                        .rows(Prop::bind(move || props.rows.with(|r| shown().into_iter().map(|i| r[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { TaskQueueVariant::Outline => DataTableVariant::Outline, TaskQueueVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| if let Some(&at) = shown().get(*i as usize) { cx.emit(TaskQueueEvent::Open(at as u32)) })
                )
                .child(
                    button().label(copy::TQ_NEXT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(TaskQueueEvent::Next))
                )
        })
    })
}
