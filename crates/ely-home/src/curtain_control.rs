//! 1508 CurtainControl: a curtain or blind: how far it is open, and keys to open, stop or close it. (compose 7fde77d6)

use ely_nsh_base::{NumberRange, Size, SliderVariant, StackVariant, button_group, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CurtainControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CurtainControlProps {
    /// The window.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// How far it is open, 0 to 100.
    #[prop(default)]
    pub position: Prop<f64>,
    /// A bar or stepped rail.
    #[prop(default)]
    pub variant: Prop<CurtainControlVariant>,
}

/// The looks of [`CurtainControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CurtainControlVariant {
    /// A bar.
    #[default]
    Bar,
    /// A stepped rail.
    Steps,
}

/// What a [`CurtainControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CurtainControlEvent {
    /// The opening moved.
    #[args(percent)]
    Position(f64),
    /// A key was pressed: 0 open, 1 stop, 2 close.
    #[args(action)]
    Act(u32),
}

/// a curtain or blind: how far it is open, and keys to open, stop or close it.
#[component]
pub fn CurtainControl(props: CurtainControlProps, cx: Scope<CurtainControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    slider().label(props.name).format(copy::CC_PERCENT()).value(Prop::bind(move || vec![props.position.get()])).range(NumberRange::new(0.0, 100.0, 5.0)).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CurtainControlVariant::Bar => SliderVariant::Bar, CurtainControlVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| cx.emit(CurtainControlEvent::Position(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    button_group().label(copy::CC_ACTIONS()).items(split(copy::CC_KEYS())).size(Size::Small).on_press(move |k: &u32| cx.emit(CurtainControlEvent::Act(*k)))
                )
        })
    })
}
