//! 1462 ShotList: the day's shots to tick off, each with its size and lens, and how many are done. (compose dd463052)

use ely_nsh_base::{CheckboxGroupVariant, LedBarVariant, Size, StackVariant, checkbox_group, led_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShotList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShotListProps {
    /// The shots.
    #[prop(default)]
    pub shots: Prop<Vec<SharedString>>,
    /// A line under each, its size and lens.
    #[prop(default)]
    pub specs: Prop<Vec<SharedString>>,
    /// The shots done.
    #[prop(default)]
    pub done: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<ShotListVariant>,
}

/// The looks of [`ShotList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShotListVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`ShotList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShotListEvent {
    /// The shots done changed.
    #[args(done)]
    Change(Vec<String>),
}

/// the day's shots to tick off, each with its size and lens, and how many are done.
#[component]
pub fn ShotList(props: ShotListProps, cx: Scope<ShotListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let done = signal(props.done.get_untracked());
            effect(move || done.set(props.done.get()));
            let share = move || props.shots.with(|s| if s.is_empty() { 0.0 } else { done.with(|d| d.len()) as f32 / s.len() as f32 });
            stack().variant(StackVariant::Column)
                .child(
                    led_bar().label(copy::SX_PROGRESS()).value(Prop::bind(share)).readout(copy::SX_PERCENT()).segments(Prop::bind(move || props.shots.with(|s| (s.len() as u32).clamp(4, 32)))).variant(LedBarVariant::Block).size(Size::Small)
                )
                .child(
                    checkbox_group().label(copy::SX_LIST()).items(props.shots).hints(props.specs).value(Prop::bind(move || done.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ShotListVariant::List => CheckboxGroupVariant::List, ShotListVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| { done.set(v.iter().map(|s| SharedString::from(s.clone())).collect()); cx.emit(ShotListEvent::Change(v.clone())) })
                )
        })
    })
}
