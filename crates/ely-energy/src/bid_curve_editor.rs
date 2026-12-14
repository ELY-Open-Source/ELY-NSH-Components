//! 2359 BidCurveEditor: a bid curve: the price-quantity curve to drag point by point or start from a preset, and a key to submit it. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, CurveEditorVariant, HeadingVariant, StackVariant, button, curve_editor, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BidCurveEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BidCurveEditorProps {
    /// The curve as quantity, price pairs, 0 to 1.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// A grid or dots.
    #[prop(default)]
    pub variant: Prop<BidCurveEditorVariant>,
}

/// The looks of [`BidCurveEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BidCurveEditorVariant {
    /// A grid.
    #[default]
    Grid,
    /// Dots.
    Dots,
}

/// What a [`BidCurveEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BidCurveEditorEvent {
    /// The curve was edited.
    #[args(points)]
    Change(Vec<f64>),
    /// The curve was submitted.
    #[args(points)]
    Submit(Vec<f64>),
}

/// a bid curve: the price-quantity curve to drag point by point or start from a preset, and a key to submit it.
#[component]
pub fn BidCurveEditor(props: BidCurveEditorProps, cx: Scope<BidCurveEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let curve = signal(props.points.get_untracked());
            effect(move || curve.set(props.points.get()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::BC_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    curve_editor().label(copy::BC_CURVE()).points(props.points).presets(split(copy::BC_PRESETS())).labels(split(copy::BC_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { BidCurveEditorVariant::Grid => CurveEditorVariant::Grid, BidCurveEditorVariant::Dots => CurveEditorVariant::Dots }))
                        .on_change(move |p: &Vec<f64>| { curve.set(p.clone()); cx.emit(BidCurveEditorEvent::Change(p.clone())) })
                )
                .child(
                    button().label(copy::BC_SUBMIT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(BidCurveEditorEvent::Submit(curve.get_untracked())))
                )
        })
    })
}
