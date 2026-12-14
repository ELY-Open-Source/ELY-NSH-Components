//! 2175 LootTableEditor: what a foe drops: each item's weight and amounts edited in a table, the chance of each drawn as a donut, and the rolls it takes on average to see the rarest. (compose d6285785)

use ely_nsh_base::{CaptionVariant, EditableTableEvent, EditableTableVariant, PieChartVariant, StackVariant, caption, editable_table, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LootTableEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LootTableEditorProps {
    /// Each drop: item, weight, least, most.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A donut or pie.
    #[prop(default)]
    pub variant: Prop<LootTableEditorVariant>,
}

/// The looks of [`LootTableEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LootTableEditorVariant {
    /// A donut.
    #[default]
    Donut,
    /// A pie.
    Pie,
}

/// What a [`LootTableEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LootTableEditorEvent {
    /// A cell changed.
    #[args(row, column, text)]
    Edit(u32, u32, String),
}

/// what a foe drops: each item's weight and amounts edited in a table, the chance of each drawn as a donut, and the rolls it takes on average to see the rarest.
#[component]
pub fn LootTableEditor(props: LootTableEditorProps, cx: Scope<LootTableEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let table = signal(props.rows.get_untracked());
            effect(move || table.set(props.rows.get()));
            let weights = move || table.with(|r| r.iter().map(|row| row.get(1).and_then(|w| w.parse::<f64>().ok()).unwrap_or(0.0)).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    editable_table().label(copy::LD_TITLE()).columns(split(copy::LD_COLUMNS())).rows(props.rows).edit(copy::LD_EDIT()).invalid(copy::LD_INVALID()).variant(EditableTableVariant::Sheet)
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; table.update(|t| if let Some(cell) = t.get_mut(*r as usize).and_then(|row| row.get_mut(*c as usize)) { *cell = SharedString::from(v.clone()) }); cx.emit(LootTableEditorEvent::Edit(*r, *c, v.clone())) })
                )
                .child(
                    pie_chart().label(copy::LD_CHANCE()).unit(copy::LD_UNIT()).total(copy::LD_TOTAL())
                        .slices(Prop::bind(move || table.with(|r| r.iter().map(|row| row.first().cloned().unwrap_or_default()).collect::<Vec<_>>()))).values(Prop::bind(weights))
                        .variant(Prop::bind(move || match props.variant.get() { LootTableEditorVariant::Donut => PieChartVariant::Donut, LootTableEditorVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    caption().variant(CaptionVariant::Note)
                        .text(Prop::bind(move || { let w = weights(); let sum: f64 = w.iter().sum(); let low = w.iter().copied().filter(|x| *x > 0.0).fold(f64::INFINITY, f64::min); SharedString::from(if low.is_finite() { copy::LD_ROLLS().replace("{n}", &format!("{:.0}", sum / low)) } else { String::new() }) }))
                )
        })
    })
}
