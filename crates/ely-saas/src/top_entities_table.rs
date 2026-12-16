//! 1071 TopEntitiesTable: the leaders by one figure: ranked rows with each value and its share of the whole, cut to the top five, ten or all from a menu, and the same leaders as bars, on a panel headed by the total. (compose ffc44666)

use ely_nsh_base::{BarChartVariant, DataTableVariant, PanelVariant, Size, bar_chart, data_table, dropdown_menu, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TopEntitiesTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TopEntitiesTableProps {
    /// The entities.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each entity's value.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Outlined, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<TopEntitiesTableVariant>,
}

/// The looks of [`TopEntitiesTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TopEntitiesTableVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`TopEntitiesTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TopEntitiesTableEvent {
    /// An entity's row was chosen.
    #[args(entity)]
    Open(u32),
}

/// the leaders by one figure: ranked rows with each value and its share of the whole, cut to the top five, ten or all from a menu, and the same leaders as bars, on a panel headed by the total.
#[component]
pub fn TopEntitiesTable(props: TopEntitiesTableProps, cx: Scope<TopEntitiesTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cut = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let order = move || { let v = props.values.get(); let mut o = (0..v.len()).collect::<Vec<_>>(); o.sort_by(|a, b| v[*b].total_cmp(&v[*a])); o.truncate(match cut.get() { 0 => 5, 1 => 10, _ => usize::MAX }); o };
            let rows = move || { let total: f64 = props.values.with(|v| v.iter().sum()); order().into_iter().enumerate().map(|(r, i)| { let v = props.values.with(|x| x[i]); vec![SharedString::from((r + 1).to_string()), props.names.with(|n| n.get(i).cloned().unwrap_or_default()), SharedString::from(format!("{v:.0} {}", props.unit.get())), SharedString::from(format!("{:.1}%", if total > 0.0 { v / total * 100.0 } else { 0.0 }))] }).collect::<Vec<_>>() };
            panel().title(copy::TE_TITLE()).meta(Prop::bind(move || SharedString::from(format!("{:.0} {}", props.values.with(|v| v.iter().sum::<f64>()), props.unit.get())))).variant(PanelVariant::Inset)
                .child(
                    dropdown_menu().label(copy::TE_CUT()).trigger(copy::TE_SHOW()).items(split(copy::TE_CUTS())).value(Prop::bind(move || cut.get())).checked(copy::TE_CHECKED()).size(Size::Small).on_change(move |i: &u32| cut.set(*i))
                )
                .child(
                    data_table().label(copy::TE_LABEL()).columns(split(copy::TE_COLUMNS())).rows(Prop::bind(rows)).empty(copy::TE_EMPTY()).sort(copy::TE_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TopEntitiesTableVariant::Outline => DataTableVariant::Outline, TopEntitiesTableVariant::Striped => DataTableVariant::Striped, TopEntitiesTableVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = order().get(*i as usize) { cx.emit(TopEntitiesTableEvent::Open(*at as u32)) } })
                )
                .child(
                    bar_chart().label(copy::TE_CHART()).unit(props.unit).variant(BarChartVariant::Grouped)
                        .series(Prop::bind(move || vec![props.unit.get()]))
                        .categories(Prop::bind(move || props.names.with(|n| order().into_iter().filter_map(|i| n.get(i).cloned()).collect::<Vec<_>>())))
                        .values(Prop::bind(move || vec![props.values.with(|v| order().into_iter().map(|i| v[i]).collect::<Vec<_>>())]))
                )
        })
    })
}
