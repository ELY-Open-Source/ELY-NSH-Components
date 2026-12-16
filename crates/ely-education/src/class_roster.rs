//! 0989 ClassRoster: the students in a class: the class and its size, a search by name or number, a table of each student with number, guardian and average, and a key to add one. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, DataTableVariant, HeadingVariant, Size, StackVariant, button, data_table, heading, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClassRoster`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClassRosterProps {
    /// The class.
    #[prop(default)]
    pub class: Prop<SharedString>,
    /// Each student: name, number, guardian, average.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Outline, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<ClassRosterVariant>,
}

/// The looks of [`ClassRoster`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClassRosterVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`ClassRoster`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClassRosterEvent {
    /// A student was opened, by index in the full list.
    #[args(student)]
    Open(u32),
    /// Adding a student was asked for.
    Add,
}

/// the students in a class: the class and its size, a search by name or number, a table of each student with number, guardian and average, and a key to add one.
#[component]
pub fn ClassRoster(props: ClassRosterProps, cx: Scope<ClassRosterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let keep = move || props.rows.with(|r| { let q = query.with(|q| q.trim().to_lowercase()); (0..r.len()).filter(|i| q.is_empty() || r[*i].iter().take(2).any(|c| c.to_lowercase().contains(&q))).collect::<Vec<_>>() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.class).index(Prop::bind(move || SharedString::from(copy::RS_SIZE().replace("{n}", &props.rows.with(|r| r.len()).to_string())))).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::RS_ADD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ClassRosterEvent::Add))
                        )
                )
                .child(
                    search_field().label(copy::RS_SEARCH()).placeholder(copy::RS_PLACEHOLDER()).clear(copy::RS_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    data_table().label(copy::RS_LABEL()).columns(split(copy::RS_COLUMNS())).empty(copy::RS_EMPTY()).sort(copy::RS_SORT())
                        .rows(Prop::bind(move || { let k = keep(); props.rows.with(|r| k.iter().map(|i| r[*i].clone()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { ClassRosterVariant::Outline => DataTableVariant::Outline, ClassRosterVariant::Striped => DataTableVariant::Striped, ClassRosterVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(ClassRosterEvent::Open(*at as u32)) } })
                )
        })
    })
}
