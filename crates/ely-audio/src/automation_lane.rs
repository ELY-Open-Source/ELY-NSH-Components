//! 1277 AutomationLane: a lane that moves one setting over time: the setting picker, read or write mode, and the curve to draw. (compose 39f40aa2)

use ely_nsh_base::{CurveEditorVariant, Size, StackVariant, curve_editor, dropdown_menu, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AutomationLane`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AutomationLaneProps {
    /// The settings that can move.
    #[prop(default)]
    pub parameters: Prop<Vec<SharedString>>,
    /// The setting shown.
    #[prop(default)]
    pub parameter: Prop<u32>,
    /// The curve as x, y pairs from 0 to 1.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// Grid or dot plot.
    #[prop(default)]
    pub variant: Prop<AutomationLaneVariant>,
}

/// The looks of [`AutomationLane`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AutomationLaneVariant {
    /// A gridded plot.
    #[default]
    Grid,
    /// A dotted plot.
    Dots,
}

/// What a [`AutomationLane`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AutomationLaneEvent {
    /// Another setting was shown.
    #[args(index)]
    Parameter(u32),
    /// The mode changed: 0 read, 1 write, 2 off.
    #[args(mode)]
    Mode(u32),
    /// The curve changed.
    #[args(points)]
    Change(Vec<f64>),
}

/// a lane that moves one setting over time: the setting picker, read or write mode, and the curve to draw.
#[component]
pub fn AutomationLane(props: AutomationLaneProps, cx: Scope<AutomationLaneEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::AL_PARAMETER()).trigger(copy::AL_PICK()).checked(copy::AL_CHECKED()).items(props.parameters).value(props.parameter).size(Size::Small).on_change(move |i: &u32| cx.emit(AutomationLaneEvent::Parameter(*i)))
                        )
                        .child(
                            segmented_control().label(copy::AL_MODE()).items(split(copy::AL_MODES())).size(Size::Small).on_change(move |i: &u32| cx.emit(AutomationLaneEvent::Mode(*i)))
                        )
                )
                .child(
                    curve_editor().label(copy::AL_CURVE()).points(props.points).presets(split(copy::AL_PRESETS())).labels(split(copy::AL_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AutomationLaneVariant::Grid => CurveEditorVariant::Grid, AutomationLaneVariant::Dots => CurveEditorVariant::Dots }))
                        .on_change(move |v: &Vec<f64>| cx.emit(AutomationLaneEvent::Change(v.clone())))
                )
        })
    })
}
