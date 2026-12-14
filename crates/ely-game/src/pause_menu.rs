//! 2092 PauseMenu: the game paused: a dialog with the time played, resume, settings, restart from checkpoint and quit to the menu. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, DialogVariant, ListVariant, Size, StackVariant, button, caption, dialog, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PauseMenu`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PauseMenuProps {
    /// Whether it shows.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Time played this session.
    #[prop(default)]
    pub played: Prop<SharedString>,
    /// Keys or a list.
    #[prop(default)]
    pub variant: Prop<PauseMenuVariant>,
}

/// The looks of [`PauseMenu`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PauseMenuVariant {
    /// A column of keys.
    #[default]
    Keys,
    /// A list.
    List,
}

/// What a [`PauseMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PauseMenuEvent {
    /// An entry was chosen: 0 resume to 3 quit.
    #[args(entry)]
    Pick(u32),
    /// It was closed.
    Close,
}

/// the game paused: a dialog with the time played, resume, settings, restart from checkpoint and quit to the menu.
#[component]
pub fn PauseMenu(props: PauseMenuProps, cx: Scope<PauseMenuEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let entries = dynamic(move || match props.variant.get() {
              PauseMenuVariant::Keys => stack().variant(StackVariant::Column).children(split(copy::PM_ITEMS()).into_iter().enumerate().map(move |(i, n)| { let i = i as u32;
                button().label(n).size(Size::Large).variant(if i == 0 { ButtonVariant::Primary } else { ButtonVariant::Outline }).on_press(move || cx.emit(PauseMenuEvent::Pick(i))).into_element()
              }).collect::<Vec<_>>()).into_element(),
              PauseMenuVariant::List => list().label(copy::PM_TITLE()).items(split(copy::PM_ITEMS())).variant(ListVariant::Rows).on_select(move |i: &u32| cx.emit(PauseMenuEvent::Pick(*i))).into_element(),
            });
            dialog().title(copy::PM_TITLE()).open(props.open).variant(DialogVariant::Outline).on_close(move || cx.emit(PauseMenuEvent::Close))
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::PM_PLAYED().replace("{time}", &props.played.get())))).variant(CaptionVariant::Note)
                )
                .child(
                    entries
                )
        })
    })
}
