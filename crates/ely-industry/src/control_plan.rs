//! 2258 ControlPlan: the control plan for a part: the phase to show, and each characteristic with its specification, how it is checked, how often, and what to do when it fails. (compose 0b56c0d9)

use ely_nsh_base::{DataTableVariant, HeadingVariant, Size, StackVariant, data_table, heading, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ControlPlan`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ControlPlanProps {
    /// The part.
    #[prop(default)]
    pub part: Prop<SharedString>,
    /// Each characteristic: characteristic, specification, method, frequency, reaction.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// 0 prototype, 1 pre-launch, 2 production.
    #[prop(default)]
    pub phase: Prop<u32>,
    /// Outline or ledger.
    #[prop(default)]
    pub variant: Prop<ControlPlanVariant>,
}

/// The looks of [`ControlPlan`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ControlPlanVariant {
    /// An outline table.
    #[default]
    Outline,
    /// A ledger.
    Ledger,
}

/// What a [`ControlPlan`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ControlPlanEvent {
    /// The phase changed.
    #[args(phase)]
    Phase(u32),
    /// A row was opened.
    #[args(row)]
    Open(u32),
}

/// the control plan for a part: the phase to show, and each characteristic with its specification, how it is checked, how often, and what to do when it fails.
#[component]
pub fn ControlPlan(props: ControlPlanProps, cx: Scope<ControlPlanEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.part).variant(HeadingVariant::Section)
                )
                .child(
                    segmented_control().label(copy::CN_PHASE()).items(split(copy::CN_PHASES())).value(props.phase).size(Size::Small).on_change(move |i: &u32| cx.emit(ControlPlanEvent::Phase(*i)))
                )
                .child(
                    data_table().label(copy::CN_TITLE()).columns(split(copy::CN_COLUMNS())).rows(props.rows).empty(copy::CN_EMPTY()).sort(copy::CN_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ControlPlanVariant::Outline => DataTableVariant::Outline, ControlPlanVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(ControlPlanEvent::Open(*i)))
                )
        })
    })
}
