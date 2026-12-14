//! 1476 RenderQueue: the renders waiting: each job with its preset, state and time, and keys to start, pause or clear done jobs. (compose dd463052)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, button_group, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RenderQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RenderQueueProps {
    /// The rows: job, preset, state, time.
    #[prop(default)]
    pub jobs: Prop<Vec<Vec<SharedString>>>,
    /// Outline or ledger rows.
    #[prop(default)]
    pub variant: Prop<RenderQueueVariant>,
}

/// The looks of [`RenderQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RenderQueueVariant {
    /// Outline rows.
    #[default]
    Outline,
    /// Ledger rows.
    Ledger,
}

/// What a [`RenderQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RenderQueueEvent {
    /// A job was chosen.
    #[args(job)]
    Select(u32),
    /// A key was pressed: 0 start, 1 pause, 2 clear done.
    #[args(action)]
    Act(u32),
}

/// the renders waiting: each job with its preset, state and time, and keys to start, pause or clear done jobs.
#[component]
pub fn RenderQueue(props: RenderQueueProps, cx: Scope<RenderQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    button_group().label(copy::RQ_ACTIONS()).items(split(copy::RQ_KEYS())).size(Size::Small).on_press(move |k: &u32| cx.emit(RenderQueueEvent::Act(*k)))
                )
                .child(
                    data_table().label(copy::RQ_TABLE()).columns(split(copy::RQ_COLUMNS())).rows(props.jobs).empty(copy::RQ_EMPTY()).sort(copy::RQ_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { RenderQueueVariant::Outline => DataTableVariant::Outline, RenderQueueVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(RenderQueueEvent::Select(*i)))
                )
        })
    })
}
