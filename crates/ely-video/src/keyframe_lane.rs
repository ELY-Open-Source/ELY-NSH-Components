//! 1397 KeyframeLane: keyframes for one setting: the setting to show, its value over the clip as a line, and keys to step between keyframes or add one. (compose dd463052)

use ely_nsh_base::{LineChartVariant, Size, StackVariant, button_group, dropdown_menu, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KeyframeLane`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KeyframeLaneProps {
    /// The settings with keyframes.
    #[prop(default)]
    pub parameters: Prop<Vec<SharedString>>,
    /// The setting's value at each keyframe.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// Each keyframe's timecode, as shown.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A line or area.
    #[prop(default)]
    pub variant: Prop<KeyframeLaneVariant>,
}

/// The looks of [`KeyframeLane`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KeyframeLaneVariant {
    /// A line.
    #[default]
    Line,
    /// A filled area.
    Area,
}

/// What a [`KeyframeLane`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyframeLaneEvent {
    /// Another setting was shown.
    #[args(index)]
    Parameter(u32),
    /// A key was pressed: 0 previous, 1 add or remove, 2 next.
    #[args(action)]
    Key(u32),
}

/// keyframes for one setting: the setting to show, its value over the clip as a line, and keys to step between keyframes or add one.
#[component]
pub fn KeyframeLane(props: KeyframeLaneProps, cx: Scope<KeyframeLaneEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = signal(0u32);
            let name = move || props.parameters.with(|p| p.get(shown.get() as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::KL_PARAMETER()).trigger(copy::KL_PICK()).checked(copy::KL_CHECKED()).items(props.parameters).value(Prop::bind(move || shown.get())).size(Size::Small)
                        .on_change(move |i: &u32| { shown.set(*i); cx.emit(KeyframeLaneEvent::Parameter(*i)) })
                )
                .child(
                    line_chart().label(Prop::bind(name)).series(Prop::bind(move || vec![name()])).values(Prop::bind(move || vec![props.values.get()])).ticks(props.times).unit(copy::KL_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { KeyframeLaneVariant::Line => LineChartVariant::Line, KeyframeLaneVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    button_group().label(copy::KL_KEYS_LABEL()).items(split(copy::KL_KEYS())).size(Size::Small).on_press(move |k: &u32| cx.emit(KeyframeLaneEvent::Key(*k)))
                )
        })
    })
}
