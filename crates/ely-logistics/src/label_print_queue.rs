//! 0738 LabelPrintQueue: labels waiting to print as a table, the printer's lamp and name, a switch to pause the queue, and a picked job printed again. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, DataTableVariant, Size, StackVariant, StatusDotVariant, TextVariant, button, data_table, stack, status_dot, switch, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LabelPrintQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LabelPrintQueueProps {
    /// Each job: label, copies, state.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The printer.
    #[prop(default)]
    pub printer: Prop<SharedString>,
    /// The printer answers.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// Outlined or ledger table.
    #[prop(default)]
    pub variant: Prop<LabelPrintQueueVariant>,
}

/// The looks of [`LabelPrintQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LabelPrintQueueVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A ledger table.
    Ledger,
}

/// What a [`LabelPrintQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LabelPrintQueueEvent {
    /// The queue was paused or resumed.
    #[args(paused)]
    Pause(bool),
    /// A job was printed again.
    #[args(job)]
    Reprint(u32),
}

/// labels waiting to print as a table, the printer's lamp and name, a switch to pause the queue, and a picked job printed again.
#[component]
pub fn LabelPrintQueue(props: LabelPrintQueueProps, cx: Scope<LabelPrintQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let paused = signal(false);
            let picked = signal(None::<u32>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            status_dot().label(Prop::bind(move || SharedString::from(if props.connected.get() { copy::LQ_ONLINE() } else { copy::LQ_OFFLINE() })))
                                .variant(Prop::bind(move || if props.connected.get() { StatusDotVariant::Online } else { StatusDotVariant::Offline }))
                        )
                        .child(
                            text().text(props.printer).variant(TextVariant::Body)
                        )
                )
                .child(
                    switch().label(copy::LQ_PAUSE()).on(copy::LQ_PAUSED()).off(copy::LQ_RUNNING()).checked(Prop::bind(move || paused.get())).on_change(move |v: &bool| { paused.set(*v); cx.emit(LabelPrintQueueEvent::Pause(*v)) })
                )
                .child(
                    data_table().label(copy::LQ_JOBS()).columns(split(copy::LQ_COLUMNS())).rows(props.rows).empty(copy::LQ_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { LabelPrintQueueVariant::Outline => DataTableVariant::Outline, LabelPrintQueueVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| picked.set(Some(*i)))
                )
                .child(
                    button().label(copy::LQ_REPRINT()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || picked.get().is_none()))
                        .on_press(move || if let Some(i) = picked.get() { cx.emit(LabelPrintQueueEvent::Reprint(i)) })
                )
        })
    })
}
