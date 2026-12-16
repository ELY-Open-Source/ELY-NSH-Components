//! 1001 StandardsAlignment: which standards a unit's lessons cover: lessons down, standards across, how strongly each lesson teaches each standard as a heat grid, and the standards no lesson covers yet. (compose 06b0671c)

use ely_nsh_base::{HeatmapVariant, ListVariant, Size, StackVariant, heatmap, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StandardsAlignment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StandardsAlignmentProps {
    /// The lessons.
    #[prop(default)]
    pub lessons: Prop<Vec<SharedString>>,
    /// The standard codes.
    #[prop(default)]
    pub standards: Prop<Vec<SharedString>>,
    /// How strongly each lesson covers each standard, 0 to 3.
    #[prop(default)]
    pub coverage: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<StandardsAlignmentVariant>,
}

/// The looks of [`StandardsAlignment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StandardsAlignmentVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`StandardsAlignment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StandardsAlignmentEvent {
    /// A cell was chosen, row by row.
    #[args(cell)]
    Select(u32),
}

/// which standards a unit's lessons cover: lessons down, standards across, how strongly each lesson teaches each standard as a heat grid, and the standards no lesson covers yet.
#[component]
pub fn StandardsAlignment(props: StandardsAlignmentProps, cx: Scope<StandardsAlignmentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let gaps = move || props.standards.with(|s| props.coverage.with(|c| s.iter().enumerate().filter(|(j, _)| c.iter().all(|r| r.get(*j).copied().unwrap_or(0.0) == 0.0)).map(|(_, x)| x.clone()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    heatmap().label(copy::SA_LABEL()).rows(props.lessons).columns(props.standards).values(props.coverage).legend(split(copy::SA_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { StandardsAlignmentVariant::Cells => HeatmapVariant::Cells, StandardsAlignmentVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(StandardsAlignmentEvent::Select(*i)))
                )
                .child(
                    list().label(copy::SA_GAPS()).items(Prop::bind(gaps)).empty(copy::SA_NO_GAPS()).variant(ListVariant::Index).size(Size::Small)
                )
        })
    })
}
