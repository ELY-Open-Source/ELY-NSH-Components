//! 2439 GridManagerList: the grid managers: who is on duty as a row of avatars, and every manager with their grid, state and open cases in a table. (compose 13cd6e1b)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, avatar_group, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GridManagerList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GridManagerListProps {
    /// The managers.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each manager's grid.
    #[prop(default)]
    pub grids: Prop<Vec<SharedString>>,
    /// Each manager's state: 0 on patrol, 1 at a case, 2 off duty.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each manager's open cases.
    #[prop(default)]
    pub cases: Prop<Vec<u32>>,
    /// Outline or striped rows.
    #[prop(default)]
    pub variant: Prop<GridManagerListVariant>,
}

/// The looks of [`GridManagerList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GridManagerListVariant {
    /// Outline rows.
    #[default]
    Outline,
    /// Striped rows.
    Striped,
}

/// What a [`GridManagerList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GridManagerListEvent {
    /// A manager was opened.
    #[args(manager)]
    Open(u32),
}

/// the grid managers: who is on duty as a row of avatars, and every manager with their grid, state and open cases in a table.
#[component]
pub fn GridManagerList(props: GridManagerListProps, cx: Scope<GridManagerListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let on = move || props.names.with(|n| props.states.with(|s| n.iter().zip(s.iter()).filter(|(_, x)| **x < 2).map(|(a, _)| a.clone()).collect::<Vec<_>>()));
            let rows = move || props.names.with(|n| (0..n.len()).map(|i| vec![n[i].clone(), props.grids.with(|g| cell(g, i)), nth(copy::GM_STATES(), props.states.with(|s| s.get(i).copied().unwrap_or(2))), SharedString::from(props.cases.with(|c| c.get(i).copied().unwrap_or(0)).to_string())]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    avatar_group().names(Prop::bind(on)).label(copy::GM_ON_DUTY()).max(6).overflow(copy::GM_OVERFLOW()).more(copy::GM_MORE()).size(Size::Small)
                )
                .child(
                    data_table().label(copy::GM_TABLE()).columns(split(copy::GM_COLUMNS())).rows(Prop::bind(rows)).empty(copy::GM_NONE()).sort(copy::GM_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { GridManagerListVariant::Outline => DataTableVariant::Outline, GridManagerListVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(GridManagerListEvent::Open(*i)))
                )
        })
    })
}
