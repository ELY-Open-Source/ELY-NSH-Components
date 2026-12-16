//! 2216 LockoutTagout: lockout and tagout: the equipment, each isolation point to lock, the people with a lock on, and a key held to apply the locks. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, HeadingVariant, HoldButtonVariant, Size, StackVariant, avatar_group, button, checkbox_group, heading, hold_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LockoutTagout`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LockoutTagoutProps {
    /// The equipment.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Each isolation point.
    #[prop(default)]
    pub points: Prop<Vec<SharedString>>,
    /// Who has a lock on.
    #[prop(default)]
    pub owners: Prop<Vec<SharedString>>,
    /// Whether it is locked out.
    #[prop(default)]
    pub locked: Prop<bool>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<LockoutTagoutVariant>,
}

/// The looks of [`LockoutTagout`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LockoutTagoutVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`LockoutTagout`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LockoutTagoutEvent {
    /// The locks were applied.
    #[args(points)]
    Lock(Vec<String>),
    /// The locks were released.
    Release,
}

/// lockout and tagout: the equipment, each isolation point to lock, the people with a lock on, and a key held to apply the locks.
#[component]
pub fn LockoutTagout(props: LockoutTagoutProps, cx: Scope<LockoutTagoutEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let isolated = signal(Vec::<String>::new());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.name).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(if props.locked.get() { copy::LT_LOCKED() } else { copy::LT_LIVE() })))
                )
                .child(
                    checkbox_group().label(copy::LT_POINTS()).items(props.points).value(Prop::bind(move || isolated.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).disabled(props.locked)
                        .variant(Prop::bind(move || match props.variant.get() { LockoutTagoutVariant::List => CheckboxGroupVariant::List, LockoutTagoutVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| isolated.set(v.clone()))
                )
                .child(
                    avatar_group().label(copy::LT_OWNERS()).names(props.owners).max(6u32).overflow(copy::LT_MORE()).more(copy::LT_MORE_LABEL()).size(Size::Small)
                )
                .child(
                    dynamic(move || if props.locked.get() {
                        button().label(copy::LT_RELEASE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(LockoutTagoutEvent::Release)).into_element()
                        } else {
                        hold_button().label(copy::LT_APPLY()).variant(HoldButtonVariant::Confirm).disabled(Prop::bind(move || isolated.with(|i| i.len()) < props.points.with(|p| p.len()))).on_confirm(move || cx.emit(LockoutTagoutEvent::Lock(isolated.get_untracked()))).into_element()
                        })
                )
        })
    })
}
