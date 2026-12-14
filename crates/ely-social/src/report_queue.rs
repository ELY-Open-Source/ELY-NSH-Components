//! 1908 ReportQueue: the reports waiting for a moderator: open or closed ones in a table of what, why, who reported it and when, and keep and remove keys for the row chosen. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, DataTableVariant, Size, StackVariant, button, caption, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReportQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReportQueueProps {
    /// What was reported.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Why each was reported.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// Who reported each.
    #[prop(default)]
    pub reporters: Prop<Vec<SharedString>>,
    /// When each was reported.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// An outline, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<ReportQueueVariant>,
}

/// The looks of [`ReportQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReportQueueVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Stripes.
    Striped,
    /// An outline.
    Outline,
}

/// What a [`ReportQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReportQueueEvent {
    /// The reported item was kept.
    #[args(report)]
    Keep(u32),
    /// The reported item was removed.
    #[args(report)]
    Remove(u32),
}

/// the reports waiting for a moderator: open or closed ones in a table of what, why, who reported it and when, and keep and remove keys for the row chosen.
#[component]
pub fn ReportQueue(props: ReportQueueProps, cx: Scope<ReportQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(None::<u32>);
            let verdict = dynamic(move || match picked.get() {
              Some(i) => stack().variant(StackVariant::Row)
                .child(caption().text(SharedString::from(copy::RX_PICKED().replace("{item}", &props.items.with(|t| t.get(i as usize).cloned().unwrap_or_default())))).variant(CaptionVariant::Note))
                .child(button().label(copy::RX_KEEP()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || { picked.set(None); cx.emit(ReportQueueEvent::Keep(i)) }))
                .child(button().label(copy::RX_REMOVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || { picked.set(None); cx.emit(ReportQueueEvent::Remove(i)) })).into_element(),
              None => caption().text(copy::RX_PICK()).variant(CaptionVariant::Note).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::RX_LABEL()).columns(split(copy::RX_COLUMNS())).empty(copy::RX_EMPTY()).sort(copy::RX_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.items.with(|it| it.iter().enumerate().map(|(i, t)| vec![t.clone(), props.reasons.with(|r| r.get(i).cloned().unwrap_or_default()), props.reporters.with(|r| r.get(i).cloned().unwrap_or_default()), props.times.with(|r| r.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ReportQueueVariant::Ledger => DataTableVariant::Ledger, ReportQueueVariant::Striped => DataTableVariant::Striped, ReportQueueVariant::Outline => DataTableVariant::Outline }))
                        .on_select(move |i: &u32| picked.set(Some(*i)))
                )
                .child(
                    verdict
                )
        })
    })
}
