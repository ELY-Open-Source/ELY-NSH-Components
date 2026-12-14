//! 1870 LikeButton: a like key: a chip that lights when pressed, beside a count in digit cells that rolls one on or off. (compose 514165b9)

use ely_nsh_base::{CounterVariant, Size, StackVariant, ToggleChipVariant, counter, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LikeButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LikeButtonProps {
    /// How many liked it before you.
    #[prop(default)]
    pub count: Prop<u32>,
    /// You like it.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// An accent or ink chip.
    #[prop(default)]
    pub variant: Prop<LikeButtonVariant>,
    /// The chip and cell size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`LikeButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LikeButtonVariant {
    /// An accent chip.
    #[default]
    Accent,
    /// An ink chip.
    Ink,
}

/// What a [`LikeButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LikeButtonEvent {
    /// The like changed.
    #[args(liked)]
    Change(bool),
}

/// a like key: a chip that lights when pressed, beside a count in digit cells that rolls one on or off.
#[component]
pub fn LikeButton(props: LikeButtonProps, cx: Scope<LikeButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.pressed.get_untracked());
            effect(move || on.set(props.pressed.get()));
            stack().variant(StackVariant::Row)
                .child(
                    toggle_chip().pressed(on).size(props.size)
                        .label(Prop::bind(move || SharedString::from(if on.get() { copy::LB_LIKED() } else { copy::LB_LIKE() })))
                        .variant(Prop::bind(move || match props.variant.get() { LikeButtonVariant::Accent => ToggleChipVariant::Accent, LikeButtonVariant::Ink => ToggleChipVariant::Ink }))
                        .on_change(move |v: &bool| { on.set(*v); cx.emit(LikeButtonEvent::Change(*v)) })
                )
                .child(
                    counter().label(copy::LB_COUNT()).value(Prop::bind(move || props.count.get() + u32::from(on.get()))).places(4u32).variant(CounterVariant::Cells).size(props.size)
                )
        })
    })
}
