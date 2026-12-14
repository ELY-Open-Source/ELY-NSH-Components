//! 2128 LobbyScreen: the lobby before a match: who is in it and how many are ready, the mode and map, a ready key for everyone and a start key for the host. (compose d6285785)

use ely_nsh_base::{AvatarGroupVariant, ButtonVariant, DropdownMenuVariant, PanelVariant, StackVariant, ToggleButtonVariant, avatar_group, button, dropdown_menu, panel, segmented_control, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LobbyScreen`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LobbyScreenProps {
    /// Who is in the lobby.
    #[prop(default)]
    pub players: Prop<Vec<SharedString>>,
    /// How many are ready.
    #[prop(default)]
    pub ready: Prop<u32>,
    /// The game mode.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The maps.
    #[prop(default)]
    pub maps: Prop<Vec<SharedString>>,
    /// The chosen map.
    #[prop(default)]
    pub map: Prop<u32>,
    /// Whether this player is the host.
    #[prop(default)]
    pub host: Prop<bool>,
    /// A stack or row of faces.
    #[prop(default)]
    pub variant: Prop<LobbyScreenVariant>,
}

/// The looks of [`LobbyScreen`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LobbyScreenVariant {
    /// A stack of faces.
    #[default]
    Stack,
    /// A row of faces.
    Row,
}

/// What a [`LobbyScreen`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LobbyScreenEvent {
    /// The ready key was toggled.
    #[args(ready)]
    Ready(bool),
    /// The mode changed.
    #[args(mode)]
    Mode(u32),
    /// The host started the match.
    Start,
}

/// the lobby before a match: who is in it and how many are ready, the mode and map, a ready key for everyone and a start key for the host.
#[component]
pub fn LobbyScreen(props: LobbyScreenProps, cx: Scope<LobbyScreenEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::LB_TITLE()).variant(PanelVariant::Ruled)
                .meta(Prop::bind(move || SharedString::from(copy::LB_READY().replace("{n}", &props.ready.get().to_string()).replace("{total}", &props.players.with(|p| p.len()).to_string()))))
                .child(
                    avatar_group().names(props.players).label(copy::LB_PLAYERS()).max(8u32).overflow(copy::LB_MORE()).more(copy::LB_SHOW_ALL())
                        .variant(Prop::bind(move || match props.variant.get() { LobbyScreenVariant::Stack => AvatarGroupVariant::Stack, LobbyScreenVariant::Row => AvatarGroupVariant::Row }))
                )
                .child(
                    segmented_control().label(copy::LB_MODE()).items(split(copy::LB_MODES())).value(props.mode).on_change(move |i: &u32| cx.emit(LobbyScreenEvent::Mode(*i)))
                )
                .child(
                    dropdown_menu().label(copy::LB_MAP()).trigger(Prop::bind(move || props.maps.with(|m| m.get(props.map.get() as usize).cloned().unwrap_or_default()))).items(props.maps).value(props.map).checked(copy::LB_CHECKED()).variant(DropdownMenuVariant::Field)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(copy::LB_READY_KEY()).variant(ToggleButtonVariant::Accent).on_change(move |v: &bool| cx.emit(LobbyScreenEvent::Ready(*v)))
                        )
                        .child(
                            button().label(copy::LB_START()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !props.host.get())).on_press(move || cx.emit(LobbyScreenEvent::Start))
                        )
                )
        })
    })
}
