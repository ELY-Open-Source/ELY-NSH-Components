//! 1580 ActionPicker: what an automation does: the device, whether it turns on, off or to a level, and the level. (compose 7fde77d6)

use ely_nsh_base::{NumberRange, SelectItem, SelectVariant, Size, SliderVariant, StackVariant, segmented_control, select, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ActionPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ActionPickerProps {
    /// The devices.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// The device chosen, by its index as text.
    #[prop(default)]
    pub device: Prop<SharedString>,
    /// The level, 0 to 100.
    #[prop(default)]
    pub level: Prop<f64>,
    /// Outline or quiet field.
    #[prop(default)]
    pub variant: Prop<ActionPickerVariant>,
}

/// The looks of [`ActionPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ActionPickerVariant {
    /// An outline field.
    #[default]
    Outline,
    /// A quiet field.
    Quiet,
}

/// What a [`ActionPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ActionPickerEvent {
    /// Another device was chosen.
    #[args(index)]
    Device(String),
    /// The action changed: 0 on, 1 off, 2 set level.
    #[args(action)]
    Act(u32),
    /// The level moved.
    #[args(percent)]
    Level(f64),
}

/// what an automation does: the device, whether it turns on, off or to a level, and the level.
#[component]
pub fn ActionPicker(props: ActionPickerProps, cx: Scope<ActionPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.devices.with(|d| d.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    select().label(copy::AN_DEVICE()).items(Prop::bind(items)).value(Prop::bind(move || Some(props.device.get()))).placeholder(copy::AN_PLACEHOLDER())
                        .variant(Prop::bind(move || match props.variant.get() { ActionPickerVariant::Outline => SelectVariant::Outline, ActionPickerVariant::Quiet => SelectVariant::Quiet }))
                        .on_change(move |v: &String| cx.emit(ActionPickerEvent::Device(v.clone())))
                )
                .child(
                    segmented_control().label(copy::AN_ACTION()).items(split(copy::AN_ACTIONS())).value(0).size(Size::Small).on_change(move |i: &u32| cx.emit(ActionPickerEvent::Act(*i)))
                )
                .child(
                    slider().label(copy::AN_LEVEL()).format(copy::AN_PERCENT()).value(Prop::bind(move || vec![props.level.get()])).range(NumberRange::new(0.0, 100.0, 5.0)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(ActionPickerEvent::Level(v.first().copied().unwrap_or(0.0))))
                )
        })
    })
}
