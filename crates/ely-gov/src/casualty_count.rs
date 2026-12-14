//! 2461 CasualtyCount: the casualty count: dead, injured, missing and rescued in counters, the time of the last update, and the count by area in bars. (compose 13cd6e1b)

use ely_nsh_base::{BarChartVariant, CounterVariant, PanelVariant, StackVariant, bar_chart, counter, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CasualtyCount`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CasualtyCountProps {
    /// Dead, injured, missing and rescued.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The areas.
    #[prop(default)]
    pub areas: Prop<Vec<SharedString>>,
    /// Each kind's count per area.
    #[prop(default)]
    pub by_area: Prop<Vec<Vec<f64>>>,
    /// When the count was updated.
    #[prop(default)]
    pub updated: Prop<SharedString>,
    /// Cells or ink counters.
    #[prop(default)]
    pub variant: Prop<CasualtyCountVariant>,
}

/// The looks of [`CasualtyCount`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CasualtyCountVariant {
    /// Cells.
    #[default]
    Cells,
    /// Ink.
    Ink,
}

/// the casualty count: dead, injured, missing and rescued in counters, the time of the last update, and the count by area in bars.
#[component]
pub fn CasualtyCount(props: CasualtyCountProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let look = move || match props.variant.get() { CasualtyCountVariant::Cells => CounterVariant::Cells, CasualtyCountVariant::Ink => CounterVariant::Ink };
            let n = move |i: usize| props.counts.with(|c| c.get(i).copied().unwrap_or(0));
            panel().title(copy::CY_TITLE()).meta(Prop::bind(move || SharedString::from(copy::CY_UPDATED().replace("{time}", &props.updated.get())))).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            counter().label(nth(copy::CY_KINDS(), 0)).value(Prop::bind(move || n(0))).places(4).variant(Prop::bind(look))
                        )
                        .child(
                            counter().label(nth(copy::CY_KINDS(), 1)).value(Prop::bind(move || n(1))).places(4).variant(Prop::bind(look))
                        )
                        .child(
                            counter().label(nth(copy::CY_KINDS(), 2)).value(Prop::bind(move || n(2))).places(4).variant(Prop::bind(look))
                        )
                        .child(
                            counter().label(nth(copy::CY_KINDS(), 3)).value(Prop::bind(move || n(3))).places(4).variant(Prop::bind(look))
                        )
                )
                .child(
                    bar_chart().label(copy::CY_AREAS()).series(split(copy::CY_KINDS())).values(props.by_area).categories(props.areas).variant(BarChartVariant::Stacked)
                )
        })
    })
}
