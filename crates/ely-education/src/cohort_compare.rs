//! 1040 CohortCompare: two groups of learners side by side: menus for the two cohorts, their scores across skills overlaid on a radar, and the gap on each skill as figures. (compose 0ca0a536)

use ely_nsh_base::{KpiStripVariant, RadarChartVariant, SelectItem, Size, StackVariant, kpi_strip, radar_chart, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CohortCompare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CohortCompareProps {
    /// The cohorts.
    #[prop(default)]
    pub cohorts: Prop<Vec<SharedString>>,
    /// The skills.
    #[prop(default)]
    pub skills: Prop<Vec<SharedString>>,
    /// Each cohort's score on each skill.
    #[prop(default)]
    pub scores: Prop<Vec<Vec<f64>>>,
    /// Filled or outlined radar.
    #[prop(default)]
    pub variant: Prop<CohortCompareVariant>,
}

/// The looks of [`CohortCompare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CohortCompareVariant {
    /// Filled.
    #[default]
    Filled,
    /// Outlined.
    Outline,
}

/// What a [`CohortCompare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CohortCompareEvent {
    /// Another pair was chosen.
    #[args(first, second)]
    Pick(u32, u32),
}

/// two groups of learners side by side: menus for the two cohorts, their scores across skills overlaid on a radar, and the gap on each skill as figures.
#[component]
pub fn CohortCompare(props: CohortCompareProps, cx: Scope<CohortCompareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let a = signal(0u32);
            let b = signal(1u32);
            let menu = move || props.cohorts.get().into_iter().enumerate().map(|(i, c)| SelectItem::new(i.to_string(), c)).collect::<Vec<_>>();
            let row = move |i: u32| props.scores.with(|s| s.get(i as usize).cloned().unwrap_or_default());
            let gaps = move || { let (x, y) = (row(a.get()), row(b.get())); x.iter().zip(&y).map(|(p, q)| SharedString::from(format!("{:+.0}", p - q))).collect::<Vec<_>>() };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            select().label(copy::CC2_FIRST()).items(Prop::bind(menu)).value(Prop::bind(move || Some(SharedString::from(a.get().to_string())))).placeholder(copy::CC2_PICK()).size(Size::Small)
                                .on_change(move |v: &String| { if let Ok(i) = v.parse() { a.set(i); cx.emit(CohortCompareEvent::Pick(i, b.get())) } })
                        )
                        .child(
                            select().label(copy::CC2_SECOND()).items(Prop::bind(menu)).value(Prop::bind(move || Some(SharedString::from(b.get().to_string())))).placeholder(copy::CC2_PICK()).size(Size::Small)
                                .on_change(move |v: &String| { if let Ok(i) = v.parse() { b.set(i); cx.emit(CohortCompareEvent::Pick(a.get(), i)) } })
                        )
                )
                .child(
                    radar_chart().label(copy::CC2_LABEL()).axes(props.skills).values(Prop::bind(move || vec![row(a.get()), row(b.get())]))
                        .series(Prop::bind(move || props.cohorts.with(|c| vec![c.get(a.get() as usize).cloned().unwrap_or_default(), c.get(b.get() as usize).cloned().unwrap_or_default()])))
                        .variant(Prop::bind(move || match props.variant.get() { CohortCompareVariant::Filled => RadarChartVariant::Filled, CohortCompareVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    kpi_strip().label(copy::CC2_GAPS()).items(props.skills).values(Prop::bind(gaps)).variant(KpiStripVariant::Strip)
                )
        })
    })
}
