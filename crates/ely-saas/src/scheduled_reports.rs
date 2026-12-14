//! 1078 ScheduledReports: reports sent on a schedule: a table of each with its cadence, recipients and next run, and a row of fields to schedule another. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, DataTableVariant, Size, StackVariant, button, data_table, segmented_control, stack, tag_input, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScheduledReports`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScheduledReportsProps {
    /// The scheduled reports.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's cadence: 0 daily, 1 weekly, 2 monthly.
    #[prop(default)]
    pub cadences: Prop<Vec<u32>>,
    /// How many people get each.
    #[prop(default)]
    pub recipients: Prop<Vec<u32>>,
    /// When each runs next.
    #[prop(default)]
    pub next: Prop<Vec<SharedString>>,
    /// Outlined, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<ScheduledReportsVariant>,
}

/// The looks of [`ScheduledReports`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScheduledReportsVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`ScheduledReports`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScheduledReportsEvent {
    /// A report's row was chosen.
    #[args(report)]
    Open(u32),
    /// Another schedule was asked for.
    #[args(cadence, emails, time)]
    Schedule(u32, Vec<String>, String),
}

/// reports sent on a schedule: a table of each with its cadence, recipients and next run, and a row of fields to schedule another.
#[component]
pub fn ScheduledReports(props: ScheduledReportsProps, cx: Scope<ScheduledReportsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cadence = signal(1u32);
            let emails = signal(Vec::<SharedString>::new());
            let at = signal(String::from("09:00"));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || props.names.with(|n| n.iter().enumerate().map(|(i, name)| vec![name.clone(),
                SharedString::from(ely_nsh_base::copy::parts(copy::SR_CADENCES()).into_iter().nth(props.cadences.with(|c| c.get(i).copied().unwrap_or(0)) as usize).unwrap_or_default()),
                SharedString::from(props.recipients.with(|r| r.get(i).copied().unwrap_or(0)).to_string()),
                props.next.with(|x| x.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::SR_LABEL()).columns(split(copy::SR_COLUMNS())).rows(Prop::bind(rows)).empty(copy::SR_EMPTY()).sort(copy::SR_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ScheduledReportsVariant::Outline => DataTableVariant::Outline, ScheduledReportsVariant::Striped => DataTableVariant::Striped, ScheduledReportsVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(ScheduledReportsEvent::Open(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::SR_EVERY()).items(split(copy::SR_CADENCES())).value(Prop::bind(move || cadence.get())).size(Size::Small).on_change(move |i: &u32| cadence.set(*i))
                        )
                        .child(
                            time_picker().label(copy::SR_AT()).value(Prop::bind(move || SharedString::from(at.get()))).size(Size::Small).on_change(move |v: &String| at.set(v.clone()))
                        )
                )
                .child(
                    tag_input().label(copy::SR_TO()).tags(Prop::bind(move || emails.get())).add(copy::SR_ADD()).placeholder(copy::SR_EMAIL()).remove(copy::SR_REMOVE()).size(Size::Small)
                        .on_add(move |v: &String| emails.update(|e| e.push(v.clone().into()))).on_remove(move |i: &u32| emails.update(|e| { if (*i as usize) < e.len() { e.remove(*i as usize); } }))
                )
                .child(
                    button().label(copy::SR_SCHEDULE()).variant(ButtonVariant::Primary).size(Size::Small)
                        .on_press(move || cx.emit(ScheduledReportsEvent::Schedule(cadence.get(), emails.get().iter().map(|s| s.to_string()).collect(), at.get())))
                )
        })
    })
}
