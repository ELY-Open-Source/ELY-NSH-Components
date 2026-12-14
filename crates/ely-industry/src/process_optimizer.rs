//! 2290 ProcessOptimizer: the process optimizer's advice: each setpoint now and as recommended side by side, the saving expected, and a key to apply the recommendation. (compose 0b56c0d9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, ComparisonVariant, StackVariant, button, caption, comparison, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProcessOptimizer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProcessOptimizerProps {
    /// Each setpoint.
    #[prop(default)]
    pub settings: Prop<Vec<SharedString>>,
    /// Each setpoint now and recommended.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// The saving expected.
    #[prop(default)]
    pub saving: Prop<SharedString>,
    /// A table or columns.
    #[prop(default)]
    pub variant: Prop<ProcessOptimizerVariant>,
}

/// The looks of [`ProcessOptimizer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProcessOptimizerVariant {
    /// A table.
    #[default]
    Table,
    /// Columns.
    Columns,
}

/// What a [`ProcessOptimizer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProcessOptimizerEvent {
    /// The recommendation was applied.
    Apply,
}

/// the process optimizer's advice: each setpoint now and as recommended side by side, the saving expected, and a key to apply the recommendation.
#[component]
pub fn ProcessOptimizer(props: ProcessOptimizerProps, cx: Scope<ProcessOptimizerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    comparison().label(copy::PO_TITLE()).products(split(copy::PO_COLUMNS())).features(props.settings).values(props.values).recommended(copy::PO_PICK()).pick(1u32)
                        .variant(Prop::bind(move || match props.variant.get() { ProcessOptimizerVariant::Table => ComparisonVariant::Table, ProcessOptimizerVariant::Columns => ComparisonVariant::Columns }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            caption().index(copy::PO_SAVING()).text(props.saving).variant(CaptionVariant::Figure)
                        )
                        .child(
                            button().label(copy::PO_APPLY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ProcessOptimizerEvent::Apply))
                        )
                )
        })
    })
}
