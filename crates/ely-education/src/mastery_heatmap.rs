//! 1026 MasteryHeatmap: how well a class has mastered each skill: students down and skills across shaded by mastery, a switch to turn the grid to skills down, and the class's weakest skill named. (compose 0ca0a536)

use ely_nsh_base::{CalloutVariant, HeatmapVariant, Size, StackVariant, callout, heatmap, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MasteryHeatmap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MasteryHeatmapProps {
    /// The students.
    #[prop(default)]
    pub students: Prop<Vec<SharedString>>,
    /// The skills.
    #[prop(default)]
    pub skills: Prop<Vec<SharedString>>,
    /// Each student's mastery of each skill, 0 to 100.
    #[prop(default)]
    pub mastery: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<MasteryHeatmapVariant>,
}

/// The looks of [`MasteryHeatmap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MasteryHeatmapVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`MasteryHeatmap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MasteryHeatmapEvent {
    /// A cell was chosen, row by row in the view shown.
    #[args(cell)]
    Select(u32),
}

/// how well a class has mastered each skill: students down and skills across shaded by mastery, a switch to turn the grid to skills down, and the class's weakest skill named.
#[component]
pub fn MasteryHeatmap(props: MasteryHeatmapProps, cx: Scope<MasteryHeatmapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let turned = signal(0u32);
            let grid = move || props.mastery.with(|m| if turned.get() == 0 { m.clone() } else { let n = m.first().map(|r| r.len()).unwrap_or(0); (0..n).map(|j| m.iter().map(|r| r.get(j).copied().unwrap_or(0.0)).collect()).collect() });
            let weakest = move || props.skills.with(|s| props.mastery.with(|m| { let mean = |j: usize| m.iter().map(|r| r.get(j).copied().unwrap_or(0.0)).sum::<f64>() / m.len().max(1) as f64;
                (0..s.len()).min_by(|a, b| mean(*a).total_cmp(&mean(*b))).map(|j| SharedString::from(copy::MH_WEAKEST().replace("{skill}", &s[j]).replace("{mean}", &format!("{:.0}", mean(j))))).unwrap_or_default() }));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::MH_VIEW()).items(split(copy::MH_VIEWS())).value(Prop::bind(move || turned.get())).size(Size::Small).on_change(move |i: &u32| turned.set(*i))
                )
                .child(
                    heatmap().label(copy::MH_LABEL()).values(Prop::bind(grid)).legend(split(copy::MH_LEGEND()))
                        .rows(Prop::bind(move || if turned.get() == 0 { props.students.get() } else { props.skills.get() }))
                        .columns(Prop::bind(move || if turned.get() == 0 { props.skills.get() } else { props.students.get() }))
                        .variant(Prop::bind(move || match props.variant.get() { MasteryHeatmapVariant::Cells => HeatmapVariant::Cells, MasteryHeatmapVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(MasteryHeatmapEvent::Select(*i)))
                )
                .child(
                    callout().title(copy::MH_FOCUS()).body(Prop::bind(weakest)).variant(CalloutVariant::Warning)
                )
        })
    })
}
