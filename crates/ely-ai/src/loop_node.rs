//! 2608 LoopNode: a loop on the board: the list it walks, the most passes allowed, the pass it is on and how far through the list it is. (compose 20975926)

use ely_nsh_base::{NumberFieldVariant, NumberRange, PanelVariant, ProgressBarVariant, Size, dropdown_menu, number_field, panel, progress_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoopNode`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoopNodeProps {
    /// The lists it can walk.
    #[prop(default)]
    pub lists: Prop<Vec<SharedString>>,
    /// The list it walks.
    #[prop(default)]
    pub list: Prop<u32>,
    /// The most passes.
    #[prop(default)]
    pub max: Prop<f64>,
    /// The pass it is on.
    #[prop(default)]
    pub pass: Prop<u32>,
    /// Items in the list.
    #[prop(default)]
    pub total: Prop<u32>,
    /// Spin or stepper.
    #[prop(default)]
    pub variant: Prop<LoopNodeVariant>,
}

/// The looks of [`LoopNode`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoopNodeVariant {
    /// A stepper.
    #[default]
    Stepper,
    /// A spin box.
    Spin,
}

/// What a [`LoopNode`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoopNodeEvent {
    /// A list was picked.
    #[args(list)]
    List(u32),
    /// The most passes changed.
    #[args(max)]
    Max(f64),
}

/// a loop on the board: the list it walks, the most passes allowed, the pass it is on and how far through the list it is.
#[component]
pub fn LoopNode(props: LoopNodeProps, cx: Scope<LoopNodeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::LO_TITLE()).variant(PanelVariant::Inset)
                .meta(Prop::bind(move || SharedString::from(copy::LO_PASS().replace("{n}", &props.pass.get().to_string()).replace("{total}", &props.total.get().to_string()))))
                .child(
                    dropdown_menu().label(copy::LO_LIST()).items(props.lists).value(props.list).checked(copy::LO_CHECKED()).size(Size::Small)
                        .trigger(Prop::bind(move || props.lists.with(|l| l.get(props.list.get() as usize).cloned().unwrap_or_default())))
                        .on_change(move |i: &u32| cx.emit(LoopNodeEvent::List(*i)))
                )
                .child(
                    number_field().label(copy::LO_MAX()).hint(copy::LO_MAX_HINT()).value(props.max).range(NumberRange::new(1.0, 1000.0, 1.0)).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { LoopNodeVariant::Stepper => NumberFieldVariant::Stepper, LoopNodeVariant::Spin => NumberFieldVariant::Spin }))
                        .on_change(move |v: &f64| cx.emit(LoopNodeEvent::Max(*v)))
                )
                .child(
                    progress_bar().label(copy::LO_DONE()).format(copy::LO_PERCENT()).variant(ProgressBarVariant::Cells).size(Size::Small)
                        .value(Prop::bind(move || { let t = props.total.get() as f64; if t <= 0.0 { 0.0 } else { (props.pass.get() as f64 / t * 100.0).clamp(0.0, 100.0) } }))
                )
        })
    })
}
