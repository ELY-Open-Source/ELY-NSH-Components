//! 2091 MainMenu: the main menu: continue, new game, load, settings, credits and quit as a column of keys, continue only with a save, and the key hints under them. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, Size, StackVariant, button, caption, kbd, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MainMenu`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MainMenuProps {
    /// Whether there is a save to continue.
    #[prop(default)]
    pub saved: Prop<bool>,
    /// Where the last save stands.
    #[prop(default)]
    pub last: Prop<SharedString>,
    /// Outline or quiet keys.
    #[prop(default)]
    pub variant: Prop<MainMenuVariant>,
}

/// The looks of [`MainMenu`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MainMenuVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Quiet keys.
    Quiet,
}

/// What a [`MainMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MainMenuEvent {
    /// An entry was pressed: 0 continue to 5 quit.
    #[args(entry)]
    Pick(u32),
}

/// the main menu: continue, new game, load, settings, credits and quit as a column of keys, continue only with a save, and the key hints under them.
#[component]
pub fn MainMenu(props: MainMenuProps, cx: Scope<MainMenuEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let entries = dynamic(move || stack().variant(StackVariant::Column).children(split(copy::MN_ITEMS()).into_iter().enumerate().map(move |(i, n)| { let i = i as u32;
              button().label(n).size(Size::Large).disabled(i == 0 && !props.saved.get())
                .variant(match (i, props.variant.get()) { (0, _) => ButtonVariant::Primary, (_, MainMenuVariant::Outline) => ButtonVariant::Outline, (_, MainMenuVariant::Quiet) => ButtonVariant::Quiet })
                .on_press(move || cx.emit(MainMenuEvent::Pick(i))).into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    caption().text(Prop::bind(move || SharedString::from(if props.saved.get() { copy::MN_LAST().replace("{place}", &props.last.get()) } else { copy::MN_NO_SAVE().to_string() }))).variant(CaptionVariant::Note)
                )
                .child(
                    entries
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            kbd().keys(split(copy::MN_SELECT_KEYS())).action(copy::MN_SELECT()).size(Size::Small)
                        )
                        .child(
                            kbd().keys(split(copy::MN_BACK_KEYS())).action(copy::MN_BACK()).size(Size::Small)
                        )
                )
        })
    })
}
