//! 2550 TaskProgressList: the agent's tasks in flight: how many are queued, running, done and failed, then each task with its state and how far along it is. (compose 20975926)

use ely_nsh_base::{BadgeVariant, KpiStripVariant, ProgressBarVariant, Size, StackVariant, badge, kpi_strip, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TaskProgressList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TaskProgressListProps {
    /// Each task.
    #[prop(default)]
    pub tasks: Prop<Vec<SharedString>>,
    /// How far each is, 0 to 100.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Each task's state: 0 queued, 1 running, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// A scan or a fill.
    #[prop(default)]
    pub variant: Prop<TaskProgressListVariant>,
}

/// The looks of [`TaskProgressList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TaskProgressListVariant {
    /// A scan.
    #[default]
    Scan,
    /// A fill.
    Fill,
}

/// the agent's tasks in flight: how many are queued, running, done and failed, then each task with its state and how far along it is.
#[component]
pub fn TaskProgressList(props: TaskProgressListProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.tasks.get().into_iter().enumerate().map(move |(i, t)| { let s = props.states.with(|v| v.get(i).copied().unwrap_or(0));
              stack().variant(StackVariant::Row)
                .child(badge().size(Size::Small).label(split(copy::TP_STATES()).get(s as usize).cloned().unwrap_or_default()).variant(match s { 1 => BadgeVariant::Live, 3 => BadgeVariant::Accent, 2 => BadgeVariant::Ink, _ => BadgeVariant::Outline }))
                .child(progress_bar().label(t).value(props.progress.with(|p| p.get(i).copied().unwrap_or(0.0))).format(copy::TP_PERCENT()).size(Size::Small)
                  .variant(match props.variant.get() { TaskProgressListVariant::Scan => ProgressBarVariant::Scan, TaskProgressListVariant::Fill => ProgressBarVariant::Fill })).into_element() }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::TP_TITLE()).items(split(copy::TP_STATES())).variant(KpiStripVariant::Strip)
                        .values(Prop::bind(move || props.states.with(|s| (0..4u32).map(|k| SharedString::from(s.iter().filter(|&&x| x == k).count().to_string())).collect::<Vec<_>>())))
                )
                .child(
                    rows
                )
        })
    })
}
