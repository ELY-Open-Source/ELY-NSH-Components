//! 2338 CellVoltageMap: cell voltages: every cell by module in a grid, the highest, the lowest and the spread, a cell to open. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, HeatmapVariant, StackVariant, description_list, heatmap, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CellVoltageMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CellVoltageMapProps {
    /// The modules.
    #[prop(default)]
    pub modules: Prop<Vec<SharedString>>,
    /// The cell positions in a module.
    #[prop(default)]
    pub cells: Prop<Vec<SharedString>>,
    /// Each cell's voltage, one list per module.
    #[prop(default)]
    pub volts: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<CellVoltageMapVariant>,
}

/// The looks of [`CellVoltageMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CellVoltageMapVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`CellVoltageMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CellVoltageMapEvent {
    /// A cell was opened.
    #[args(cell)]
    Open(u32),
}

/// cell voltages: every cell by module in a grid, the highest, the lowest and the spread, a cell to open.
#[component]
pub fn CellVoltageMap(props: CellVoltageMapProps, cx: Scope<CellVoltageMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let all = move || props.volts.with(|v| v.iter().flatten().copied().collect::<Vec<_>>());
            let stats = move || { let v = all(); let hi = v.iter().copied().fold(f64::MIN, f64::max); let lo = v.iter().copied().fold(f64::MAX, f64::min);
              if v.is_empty() { vec![SharedString::default(); 3] } else { vec![format!("{hi:.3}").into(), format!("{lo:.3}").into(), format!("{:.0}", (hi - lo) * 1000.0).into()] } };
            stack().variant(StackVariant::Column)
                .child(
                    heatmap().label(copy::CV_TITLE()).rows(props.modules).columns(props.cells).values(props.volts).legend(split(copy::CV_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { CellVoltageMapVariant::Cells => HeatmapVariant::Cells, CellVoltageMapVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(CellVoltageMapEvent::Open(*i)))
                )
                .child(
                    description_list().title(copy::CV_SPREAD()).terms(split(copy::CV_TERMS())).details(Prop::bind(stats)).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
