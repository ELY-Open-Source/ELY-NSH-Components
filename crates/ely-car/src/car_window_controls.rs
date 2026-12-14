//! 1677 CarWindowControls: the four windows, a tall slider each for how far it is open, and keys to close or vent all. (compose eaaaed5c)

use ely_nsh_base::{ButtonGroupVariant, NumberRange, SliderVariant, StackVariant, button_group, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CarWindowControls`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CarWindowControlsProps {
    /// Each window open, 0 shut to 100: front left, front right, rear left, rear right.
    #[prop(default)]
    pub open: Prop<Vec<f64>>,
    /// Outline or primary keys.
    #[prop(default)]
    pub variant: Prop<CarWindowControlsVariant>,
}

/// The looks of [`CarWindowControls`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CarWindowControlsVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Primary keys.
    Primary,
}

/// What a [`CarWindowControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CarWindowControlsEvent {
    /// A window moved.
    #[args(window, percent)]
    Window(u32, f64),
    /// 0 close all, 1 vent all.
    #[args(action)]
    All(u32),
}

/// the four windows, a tall slider each for how far it is open, and keys to close or vent all.
#[component]
pub fn CarWindowControls(props: CarWindowControlsProps, cx: Scope<CarWindowControlsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let names = ely_nsh_base::copy::parts(copy::WN_WINDOWS()).into_iter().collect::<Vec<_>>();
            let window = move |i: u32| slider().label(names[i as usize].clone()).format(copy::WN_PERCENT()).value(Prop::bind(move || vec![props.open.with(|o| o.get(i as usize).copied().unwrap_or(0.0))])).range(NumberRange::new(0.0, 100.0, 5.0)).variant(SliderVariant::Vertical)
              .on_change(move |v: &Vec<f64>| cx.emit(CarWindowControlsEvent::Window(i, v.first().copied().unwrap_or(0.0))));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            window(0)
                        )
                        .child(
                            window(1)
                        )
                        .child(
                            window(2)
                        )
                        .child(
                            window(3)
                        )
                )
                .child(
                    button_group().label(copy::WN_ALL()).items(split(copy::WN_ACTIONS()))
                        .variant(Prop::bind(move || match props.variant.get() { CarWindowControlsVariant::Outline => ButtonGroupVariant::Outline, CarWindowControlsVariant::Primary => ButtonGroupVariant::Primary }))
                        .on_press(move |i: &u32| cx.emit(CarWindowControlsEvent::All(*i)))
                )
        })
    })
}
