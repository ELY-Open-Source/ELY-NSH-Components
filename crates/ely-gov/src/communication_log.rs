//! 2465 CommunicationLog: the command communication log: a field to search it, every message with time, sender, receiver and channel in a ledger, and the channels busy now. (compose 5fb7f096)

use ely_nsh_base::{DataTableVariant, SearchFieldVariant, Size, StackVariant, StatusBarVariant, data_table, search_field, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommunicationLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommunicationLogProps {
    /// Each message: time, from, to, channel, text.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The channels.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// Messages in the last hour on each channel.
    #[prop(default)]
    pub busy: Prop<Vec<SharedString>>,
    /// Outline or ledger rows.
    #[prop(default)]
    pub variant: Prop<CommunicationLogVariant>,
}

/// The looks of [`CommunicationLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommunicationLogVariant {
    /// Outline rows.
    #[default]
    Outline,
    /// Ledger rows.
    Ledger,
}

/// What a [`CommunicationLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommunicationLogEvent {
    /// A message was chosen.
    #[args(message)]
    Select(u32),
}

/// the command communication log: a field to search it, every message with time, sender, receiver and channel in a ledger, and the channels busy now.
#[component]
pub fn CommunicationLog(props: CommunicationLogProps, cx: Scope<CommunicationLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(SharedString::default());
            let shown = move || { let q = query.get().to_lowercase(); props.rows.with(|r| r.iter().enumerate().filter(|(_, row)| row.iter().any(|c| c.to_lowercase().contains(&q))).map(|(i, _)| i).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::CM_FIND()).value(Prop::bind(move || query.get())).placeholder(copy::CM_FIND_HINT()).clear(copy::CM_CLEAR()).variant(SearchFieldVariant::Quiet)
                        .on_change(move |v: &String| query.set(SharedString::from(v.clone())))
                )
                .child(
                    data_table().label(copy::CM_LOG()).columns(split(copy::CM_COLUMNS())).rows(Prop::bind(move || shown().into_iter().map(|i| props.rows.with(|r| r[i].clone())).collect::<Vec<_>>())).empty(copy::CM_NONE()).sort(copy::CM_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CommunicationLogVariant::Outline => DataTableVariant::Outline, CommunicationLogVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(CommunicationLogEvent::Select(*n as u32)) })
                )
                .child(
                    status_bar().label(copy::CM_CHANNELS()).items(props.channels).values(props.busy).variant(StatusBarVariant::Ink)
                )
        })
    })
}
