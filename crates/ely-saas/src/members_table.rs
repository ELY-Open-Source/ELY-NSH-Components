//! 1083 MembersTable: the people in a workspace: a search and a role filter over a table of name, email, role and last activity, with a key to invite more. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, DataTableVariant, Size, StackVariant, button, data_table, search_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MembersTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MembersTableProps {
    /// The members.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each member's email.
    #[prop(default)]
    pub emails: Prop<Vec<SharedString>>,
    /// Each member's role: 0 owner, 1 admin, 2 member, 3 guest.
    #[prop(default)]
    pub roles: Prop<Vec<u32>>,
    /// When each was last active.
    #[prop(default)]
    pub active: Prop<Vec<SharedString>>,
    /// Outlined, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<MembersTableVariant>,
}

/// The looks of [`MembersTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MembersTableVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`MembersTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MembersTableEvent {
    /// A member's row was chosen.
    #[args(member)]
    Open(u32),
    /// Inviting people was asked for.
    Invite,
}

/// the people in a workspace: a search and a role filter over a table of name, email, role and last activity, with a key to invite more.
#[component]
pub fn MembersTable(props: MembersTableProps, cx: Scope<MembersTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let role = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || { let q = query.get().to_lowercase(); props.names.with(|n| n.iter().enumerate().filter(|(i, x)| (x.to_lowercase().contains(&q) || props.emails.with(|e| e.get(*i).is_some_and(|m| m.to_lowercase().contains(&q)))) && (role.get() == 0 || props.roles.with(|r| r.get(*i).copied()) == Some(role.get() - 1))).map(|(i, _)| i).collect::<Vec<_>>()) };
            let rows = move || keep().into_iter().map(|i| vec![props.names.with(|n| n[i].clone()), props.emails.with(|e| e.get(i).cloned().unwrap_or_default()),
                SharedString::from(ely_nsh_base::copy::parts(copy::MB_ROLES()).into_iter().nth(props.roles.with(|r| r.get(i).copied().unwrap_or(2)) as usize + 1).unwrap_or_default()), props.active.with(|a| a.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            search_field().label(copy::MB_SEARCH()).placeholder(copy::MB_FIND()).clear(copy::MB_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                        )
                        .child(
                            segmented_control().label(copy::MB_ROLE()).items(split(copy::MB_ROLES())).value(Prop::bind(move || role.get())).size(Size::Small).on_change(move |i: &u32| role.set(*i))
                        )
                        .child(
                            button().label(copy::MB_INVITE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(MembersTableEvent::Invite))
                        )
                )
                .child(
                    data_table().label(copy::MB_LABEL()).columns(split(copy::MB_COLUMNS())).rows(Prop::bind(rows)).empty(copy::MB_EMPTY()).sort(copy::MB_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MembersTableVariant::Outline => DataTableVariant::Outline, MembersTableVariant::Striped => DataTableVariant::Striped, MembersTableVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(MembersTableEvent::Open(*at as u32)) } })
                )
        })
    })
}
