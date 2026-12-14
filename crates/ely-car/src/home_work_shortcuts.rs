//! 1648 HomeWorkShortcuts: two cards to set off home or to work, each with the time it takes now. (compose eaaaed5c)

use ely_nsh_base::{CardVariant, StackVariant, card, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HomeWorkShortcuts`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HomeWorkShortcutsProps {
    /// The time home, then to work.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Outline or rail cards.
    #[prop(default)]
    pub variant: Prop<HomeWorkShortcutsVariant>,
}

/// The looks of [`HomeWorkShortcuts`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HomeWorkShortcutsVariant {
    /// Outline cards.
    #[default]
    Outline,
    /// Rail cards.
    Rail,
}

/// What a [`HomeWorkShortcuts`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HomeWorkShortcutsEvent {
    /// 0 home, 1 work.
    #[args(place)]
    Go(u32),
}

/// two cards to set off home or to work, each with the time it takes now.
#[component]
pub fn HomeWorkShortcuts(props: HomeWorkShortcutsProps, cx: Scope<HomeWorkShortcutsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let look = move || match props.variant.get() { HomeWorkShortcutsVariant::Outline => CardVariant::Outline, HomeWorkShortcutsVariant::Rail => CardVariant::Rail };
            let time = move |i: usize| move || props.times.with(|t| t.get(i).cloned().unwrap_or_default());
            stack().variant(StackVariant::Row)
                .child(
                    card().title(copy::HW_HOME()).meta(Prop::bind(time(0))).action(copy::HW_GO()).variant(Prop::bind(look)).on_action(move || cx.emit(HomeWorkShortcutsEvent::Go(0)))
                )
                .child(
                    card().title(copy::HW_WORK()).meta(Prop::bind(time(1))).action(copy::HW_GO()).variant(Prop::bind(look)).on_action(move || cx.emit(HomeWorkShortcutsEvent::Go(1)))
                )
        })
    })
}
