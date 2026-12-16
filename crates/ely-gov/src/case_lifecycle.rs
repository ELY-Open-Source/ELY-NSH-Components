//! 2438 CaseLifecycle: a case's closed loop: the six stages from report to closing with when each was reached, and a ring of how far the case has come. (compose 5fb7f096)

use ely_nsh_base::{CardVariant, ProgressRingVariant, Size, StepsNavVariant, card, progress_ring, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CaseLifecycle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CaseLifecycleProps {
    /// The case.
    #[prop(default)]
    pub case: Prop<SharedString>,
    /// When each stage was reached.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The stage the case is in.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A column or a row.
    #[prop(default)]
    pub variant: Prop<CaseLifecycleVariant>,
}

/// The looks of [`CaseLifecycle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CaseLifecycleVariant {
    /// A column.
    #[default]
    Column,
    /// A row.
    Row,
}

/// What a [`CaseLifecycle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CaseLifecycleEvent {
    /// A stage was opened.
    #[args(stage)]
    Open(u32),
}

/// a case's closed loop: the six stages from report to closing with when each was reached, and a ring of how far the case has come.
#[component]
pub fn CaseLifecycle(props: CaseLifecycleProps, cx: Scope<CaseLifecycleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.case).meta(copy::CL_META()).variant(CardVariant::Outline)
                .child(
                    progress_ring().label(copy::CL_LOOP()).value(Prop::bind(move || props.current.get().min(5) as f64 / 5.0 * 100.0)).format(copy::CL_FORMAT()).variant(ProgressRingVariant::Segments).size(Size::Small)
                )
                .child(
                    steps_nav().label(copy::CL_STAGES()).steps(split(copy::CL_STEPS())).descriptions(props.times).current(props.current).step(copy::CL_STEP()).done(copy::CL_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { CaseLifecycleVariant::Column => StepsNavVariant::Column, CaseLifecycleVariant::Row => StepsNavVariant::Row }))
                        .on_change(move |i: &u32| cx.emit(CaseLifecycleEvent::Open(*i)))
                )
        })
    })
}
