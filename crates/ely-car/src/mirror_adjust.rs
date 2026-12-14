//! 1679 MirrorAdjust: the door mirrors: which mirror, a pad to aim it, and a switch to fold them in. (compose eaaaed5c)

use ely_nsh_base::{Size, StackVariant, XYPadEvent, XYPadVariant, segmented_control, stack, switch, xy_pad};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MirrorAdjust`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MirrorAdjustProps {
    /// 0 left, 1 right.
    #[prop(default)]
    pub side: Prop<u32>,
    /// Left to right, then down to up, each 0 to 1.
    #[prop(default)]
    pub aim: Prop<Vec<f32>>,
    /// The mirrors are folded.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A grid or scope pad.
    #[prop(default)]
    pub variant: Prop<MirrorAdjustVariant>,
}

/// The looks of [`MirrorAdjust`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MirrorAdjustVariant {
    /// A grid pad.
    #[default]
    Grid,
    /// A scope pad.
    Scope,
}

/// What a [`MirrorAdjust`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MirrorAdjustEvent {
    /// Another mirror was chosen.
    #[args(side)]
    Side(u32),
    /// The mirror moved.
    #[args(x, y)]
    Aim(f32, f32),
    /// The fold switch changed.
    #[args(folded)]
    Fold(bool),
}

/// the door mirrors: which mirror, a pad to aim it, and a switch to fold them in.
#[component]
pub fn MirrorAdjust(props: MirrorAdjustProps, cx: Scope<MirrorAdjustEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::MA_MIRROR()).items(split(copy::MA_SIDES())).value(props.side).size(Size::Small).on_change(move |i: &u32| cx.emit(MirrorAdjustEvent::Side(*i)))
                )
                .child(
                    xy_pad().label(copy::MA_AIM()).labels(split(copy::MA_AXES())).value(props.aim).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MirrorAdjustVariant::Grid => XYPadVariant::Grid, MirrorAdjustVariant::Scope => XYPadVariant::Scope }))
                        .on_change(move |e: &XYPadEvent| { let XYPadEvent::Change(x, y) = e; cx.emit(MirrorAdjustEvent::Aim(*x, *y)) })
                )
                .child(
                    switch().label(copy::MA_FOLD()).on(copy::MA_FOLDED()).off(copy::MA_OUT()).checked(props.checked).on_change(move |v: &bool| cx.emit(MirrorAdjustEvent::Fold(*v)))
                )
        })
    })
}
