//! 1095 AuditLogTable: the audit trail: active filters as tags over a table of who did what to which item and when, paged, with a key to export. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, DataTableVariant, Size, StackVariant, button, data_table, filter_bar, pagination, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AuditLogTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AuditLogTableProps {
    /// Who acted.
    #[prop(default)]
    pub actors: Prop<Vec<SharedString>>,
    /// What each did.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// What each acted on.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// When each happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The filters in force.
    #[prop(default)]
    pub filters: Prop<Vec<SharedString>>,
    /// How many pages there are.
    #[prop(default)]
    pub pages: Prop<u32>,
    /// Outlined, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<AuditLogTableVariant>,
}

/// The looks of [`AuditLogTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AuditLogTableVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`AuditLogTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AuditLogTableEvent {
    /// An entry's row was chosen.
    #[args(entry)]
    Open(u32),
    /// Another page was asked for.
    #[args(page)]
    Page(u32),
    /// Adding a filter was asked for.
    Filter,
    /// A filter was removed.
    #[args(filter)]
    Unfilter(u32),
    /// Exporting was asked for.
    Export,
}

/// the audit trail: active filters as tags over a table of who did what to which item and when, paged, with a key to export.
#[component]
pub fn AuditLogTable(props: AuditLogTableProps, cx: Scope<AuditLogTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let page = signal(1u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || props.actors.with(|a| a.iter().enumerate().map(|(i, who)| vec![props.times.with(|t| t.get(i).cloned().unwrap_or_default()), who.clone(), props.actions.with(|x| x.get(i).cloned().unwrap_or_default()), props.targets.with(|x| x.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            filter_bar().label(copy::AL_FILTERS()).filters(props.filters).add(copy::AL_ADD()).clear(copy::AL_CLEAR()).remove(copy::AL_REMOVE()).count(copy::AL_COUNT()).results(Prop::bind(move || props.actors.with(|a| a.len() as u32)))
                                .on_add(move || cx.emit(AuditLogTableEvent::Filter)).on_remove(move |i: &u32| cx.emit(AuditLogTableEvent::Unfilter(*i)))
                        )
                        .child(
                            button().label(copy::AL_EXPORT()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(AuditLogTableEvent::Export))
                        )
                )
                .child(
                    data_table().label(copy::AL_LABEL()).columns(split(copy::AL_COLUMNS())).rows(Prop::bind(rows)).empty(copy::AL_EMPTY()).sort(copy::AL_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AuditLogTableVariant::Outline => DataTableVariant::Outline, AuditLogTableVariant::Striped => DataTableVariant::Striped, AuditLogTableVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(AuditLogTableEvent::Open(*i)))
                )
                .child(
                    pagination().page(Prop::bind(move || page.get())).total(props.pages).label(copy::AL_PAGES()).previous(copy::AL_PREVIOUS()).next(copy::AL_NEXT()).page_label(copy::AL_PAGE()).ellipsis(copy::AL_MORE())
                        .on_change(move |p: &u32| { page.set(*p); cx.emit(AuditLogTableEvent::Page(*p)) })
                )
        })
    })
}
