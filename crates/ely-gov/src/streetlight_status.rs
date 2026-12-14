//! 2511 StreetlightStatus: the streetlights: how many are on, off and faulty, the faulty lights with their street and fault, and a key to order a repair. (compose 13cd6e1b)

use ely_nsh_base::{ButtonVariant, DataTableVariant, PieChartVariant, Size, StackVariant, button, data_table, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StreetlightStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StreetlightStatusProps {
    /// Lights on, off and faulty.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// Each faulty light: number, street, fault, since.
    #[prop(default)]
    pub faults: Prop<Vec<Vec<SharedString>>>,
    /// A pie or a donut.
    #[prop(default)]
    pub variant: Prop<StreetlightStatusVariant>,
}

/// The looks of [`StreetlightStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StreetlightStatusVariant {
    /// A pie.
    #[default]
    Pie,
    /// A donut.
    Donut,
}

/// What a [`StreetlightStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StreetlightStatusEvent {
    /// A repair was ordered.
    #[args(light)]
    Repair(u32),
}

/// the streetlights: how many are on, off and faulty, the faulty lights with their street and fault, and a key to order a repair.
#[component]
pub fn StreetlightStatus(props: StreetlightStatusProps, cx: Scope<StreetlightStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(Option::<u32>::None);
            stack().variant(StackVariant::Column)
                .child(
                    pie_chart().label(copy::SS_STATES()).slices(split(copy::SS_SLICES())).values(props.counts).unit(copy::SS_UNIT()).total(copy::SS_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { StreetlightStatusVariant::Pie => PieChartVariant::Pie, StreetlightStatusVariant::Donut => PieChartVariant::Donut }))
                )
                .child(
                    data_table().label(copy::SS_FAULTS()).columns(split(copy::SS_COLUMNS())).rows(props.faults).empty(copy::SS_NONE()).sort(copy::SS_SORT()).variant(DataTableVariant::Outline).size(Size::Small)
                        .on_select(move |i: &u32| at.set(Some(*i)))
                )
                .child(
                    button().label(copy::SS_REPAIR()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || at.get().is_none()))
                        .on_press(move || if let Some(i) = at.get() { cx.emit(StreetlightStatusEvent::Repair(i)) })
                )
        })
    })
}
