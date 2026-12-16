//! 1007 TimetableGrid: a week's timetable: the class picked from a menu, periods down and weekdays across with the subject and room in each cell, and the period chosen read out day by day. (compose 06b0671c)

use ely_nsh_base::{DataTableVariant, DescriptionListVariant, SelectItem, Size, StackVariant, data_table, description_list, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TimetableGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TimetableGridProps {
    /// The classes whose timetables can be shown.
    #[prop(default)]
    pub classes: Prop<Vec<SharedString>>,
    /// The periods with their times.
    #[prop(default)]
    pub periods: Prop<Vec<SharedString>>,
    /// Each class's cells: per period, one subject and room per weekday.
    #[prop(default)]
    pub cells: Prop<Vec<Vec<Vec<SharedString>>>>,
    /// Outline, striped or ledger grid.
    #[prop(default)]
    pub variant: Prop<TimetableGridVariant>,
}

/// The looks of [`TimetableGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TimetableGridVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`TimetableGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimetableGridEvent {
    /// Another class was shown.
    #[args(class_index)]
    Class(u32),
    /// A period was chosen.
    #[args(period)]
    Select(u32),
}

/// a week's timetable: the class picked from a menu, periods down and weekdays across with the subject and room in each cell, and the period chosen read out day by day.
#[component]
pub fn TimetableGrid(props: TimetableGridProps, cx: Scope<TimetableGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let class = signal(0u32);
            let period = signal(None::<u32>);
            let grid = move || props.cells.with(|c| c.get(class.get() as usize).cloned().unwrap_or_default());
            let rows = move || { let g = grid(); props.periods.with(|p| p.iter().enumerate().map(|(i, name)| { let mut row = vec![name.clone()]; row.extend(g.get(i).cloned().unwrap_or_default()); row }).collect::<Vec<_>>()) };
            stack().variant(StackVariant::Column)
                .child(
                    select().label(copy::TT_CLASS()).items(Prop::bind(move || props.classes.get().into_iter().enumerate().map(|(i, c)| SelectItem::new(i.to_string(), c)).collect::<Vec<_>>()))
                        .value(Prop::bind(move || Some(SharedString::from(class.get().to_string())))).placeholder(copy::TT_PICK()).size(Size::Small)
                        .on_change(move |v: &String| { if let Ok(i) = v.parse() { class.set(i); period.set(None); cx.emit(TimetableGridEvent::Class(i)) } })
                )
                .child(
                    data_table().label(copy::TT_LABEL()).columns(split(copy::TT_COLUMNS())).rows(Prop::bind(rows)).empty(copy::TT_EMPTY()).sort(copy::TT_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TimetableGridVariant::Outline => DataTableVariant::Outline, TimetableGridVariant::Striped => DataTableVariant::Striped, TimetableGridVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { period.set(Some(*i)); cx.emit(TimetableGridEvent::Select(*i)) })
                )
                .child(
                    description_list().title(Prop::bind(move || period.get().and_then(|i| props.periods.with(|p| p.get(i as usize).cloned())).unwrap_or_else(|| SharedString::from(copy::TT_CHOOSE()))))
                        .terms(split(copy::TT_DAYS())).details(Prop::bind(move || period.get().and_then(|i| grid().get(i as usize).cloned()).unwrap_or_default())).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
