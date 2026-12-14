//! 2244 DefectPareto: which defects matter most: defect counts as tiles sized by share, and each defect's count, share and running share in a table. (compose 0b56c0d9)

use ely_nsh_base::{Size, StackVariant, TreemapVariant, data_table, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DefectPareto`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DefectParetoProps {
    /// Each defect, most first.
    #[prop(default)]
    pub defects: Prop<Vec<SharedString>>,
    /// Each defect's count.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// Tiles or outlines.
    #[prop(default)]
    pub variant: Prop<DefectParetoVariant>,
}

/// The looks of [`DefectPareto`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DefectParetoVariant {
    /// Tiles.
    #[default]
    Tiles,
    /// Outlines.
    Outline,
}

/// What a [`DefectPareto`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DefectParetoEvent {
    /// A defect was opened.
    #[args(defect)]
    Open(u32),
}

/// which defects matter most: defect counts as tiles sized by share, and each defect's count, share and running share in a table.
#[component]
pub fn DefectPareto(props: DefectParetoProps, cx: Scope<DefectParetoEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    treemap().label(copy::DF_TITLE()).items(props.defects).values(props.counts).unit(copy::DF_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { DefectParetoVariant::Tiles => TreemapVariant::Tiles, DefectParetoVariant::Outline => TreemapVariant::Outline }))
                )
                .child(
                    data_table().label(copy::DF_TABLE()).columns(split(copy::DF_COLUMNS())).empty(copy::DF_EMPTY()).sort(copy::DF_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || { let total = props.counts.with(|c| c.iter().sum::<f64>()).max(1.0); let mut run = 0.0;
                        props.defects.with(|d| d.iter().enumerate().map(|(i, n)| { let c = props.counts.with(|v| v.get(i).copied().unwrap_or(0.0)); run += c;
                        vec![n.clone(), SharedString::from(format!("{c:.0}")), SharedString::from(format!("{:.0}%", c / total * 100.0)), SharedString::from(format!("{:.0}%", run / total * 100.0))] }).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| cx.emit(DefectParetoEvent::Open(*i)))
                )
        })
    })
}
