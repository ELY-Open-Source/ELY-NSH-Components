//! 1754 TransferSteps: the legs of a journey as steps to follow: walk, ride, change; the current one described, with the changes, walking and total time over them. (compose f117ead0)

use ely_nsh_base::{KpiStripVariant, StackVariant, StepsNavVariant, kpi_strip, stack, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransferSteps`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransferStepsProps {
    /// The steps.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// What each step involves.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The step the user is on.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Changes, walking and total time, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// A column or a row.
    #[prop(default)]
    pub variant: Prop<TransferStepsVariant>,
}

/// The looks of [`TransferSteps`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransferStepsVariant {
    /// A column.
    #[default]
    Column,
    /// A row.
    Row,
}

/// What a [`TransferSteps`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransferStepsEvent {
    /// A step was picked.
    #[args(step)]
    Change(u32),
}

/// the legs of a journey as steps to follow: walk, ride, change; the current one described, with the changes, walking and total time over them.
#[component]
pub fn TransferSteps(props: TransferStepsProps, cx: Scope<TransferStepsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::TX_FIGURES()).items(split(copy::TX_ITEMS())).values(props.figures).variant(KpiStripVariant::Strip)
                )
                .child(
                    steps_nav().label(copy::TX_LABEL()).steps(props.steps).descriptions(props.details).current(props.current).step(copy::TX_STEP()).done(copy::TX_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { TransferStepsVariant::Column => StepsNavVariant::Column, TransferStepsVariant::Row => StepsNavVariant::Row }))
                        .on_change(move |i: &u32| cx.emit(TransferStepsEvent::Change(*i)))
                )
        })
    })
}
