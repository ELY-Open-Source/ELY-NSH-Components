//! 1228 MigrationList: the schema's migrations: how many are pending, keys to run them or roll back the last, and every migration with its version, name, when it ran and its state. (compose 82517136)

use ely_nsh_base::{BadgeVariant, DataTableVariant, Size, StackVariant, badge, button_group, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MigrationList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MigrationListProps {
    /// Each migration's version, oldest first.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// Each migration's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// When each ran; empty while pending.
    #[prop(default)]
    pub applied: Prop<Vec<SharedString>>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<MigrationListVariant>,
}

/// The looks of [`MigrationList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MigrationListVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`MigrationList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MigrationListEvent {
    /// The pending migrations were run.
    Run,
    /// The last applied migration was rolled back.
    Rollback,
}

/// the schema's migrations: how many are pending, keys to run them or roll back the last, and every migration with its version, name, when it ran and its state.
#[component]
pub fn MigrationList(props: MigrationListProps, cx: Scope<MigrationListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pending = move || props.applied.with(|a| props.versions.with(|v| (0..v.len()).filter(|i| a.get(*i).is_none_or(|x| x.is_empty())).count()));
            let rows = move || props.versions.with(|v| props.names.with(|n| props.applied.with(|a| (0..v.len()).map(|i| { let at = a.get(i).cloned().unwrap_or_default();
                vec![v[i].clone(), n.get(i).cloned().unwrap_or_default(), at.clone(), SharedString::from(ely_nsh_base::copy::parts(copy::MG_STATES()).into_iter().nth(at.is_empty() as usize).unwrap_or_default())] }).collect::<Vec<_>>())));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(copy::MG_PENDING().replace("{n}", &pending().to_string())))).variant(BadgeVariant::Accent).size(Size::Small)
                        )
                        .child(
                            button_group().label(copy::MG_ACTIONS()).items(split(copy::MG_KEYS())).size(Size::Small)
                                .on_press(move |i: &u32| if *i == 0 { cx.emit(MigrationListEvent::Run) } else { cx.emit(MigrationListEvent::Rollback) })
                        )
                )
                .child(
                    data_table().label(copy::MG_LABEL()).columns(split(copy::MG_COLUMNS())).rows(Prop::bind(rows)).empty(copy::MG_EMPTY()).sort(copy::MG_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MigrationListVariant::Outline => DataTableVariant::Outline, MigrationListVariant::Striped => DataTableVariant::Striped, MigrationListVariant::Ledger => DataTableVariant::Ledger }))
                )
        })
    })
}
