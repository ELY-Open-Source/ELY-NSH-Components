//! 2133 TeamSelect: picking a side: the two teams side by side with their players and room left, a key to join each, and a key to balance the teams. (compose d6285785)

use ely_nsh_base::{ButtonVariant, ListVariant, PanelVariant, Size, StackVariant, button, list, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TeamSelect`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TeamSelectProps {
    /// The two teams.
    #[prop(default)]
    pub teams: Prop<Vec<SharedString>>,
    /// Each team's players.
    #[prop(default)]
    pub rosters: Prop<Vec<Vec<SharedString>>>,
    /// How many a team holds.
    #[prop(default)]
    pub room: Prop<u32>,
    /// The team this player is on.
    #[prop(default)]
    pub mine: Prop<u32>,
    /// Ruled or ink panels.
    #[prop(default)]
    pub variant: Prop<TeamSelectVariant>,
}

/// The looks of [`TeamSelect`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TeamSelectVariant {
    /// Ruled panels.
    #[default]
    Ruled,
    /// Ink panels.
    Ink,
}

/// What a [`TeamSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TeamSelectEvent {
    /// A team was joined.
    #[args(team)]
    Join(u32),
    /// Balance was asked for.
    Balance,
}

/// picking a side: the two teams side by side with their players and room left, a key to join each, and a key to balance the teams.
#[component]
pub fn TeamSelect(props: TeamSelectProps, cx: Scope<TeamSelectEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let side = move |t: usize| { let t32 = t as u32;
              let roster = props.rosters.with(|r| r.get(t).cloned().unwrap_or_default());
              let full = roster.len() as u32 >= props.room.get();
              panel().title(props.teams.with(|n| n.get(t).cloned().unwrap_or_default())).meta(SharedString::from(copy::TM_ROOM().replace("{n}", &roster.len().to_string()).replace("{max}", &props.room.get().to_string())))
                .variant(match props.variant.get() { TeamSelectVariant::Ruled => PanelVariant::Ruled, TeamSelectVariant::Ink => PanelVariant::Ink })
                .child(list().label(copy::TM_PLAYERS()).items(roster).empty(copy::TM_EMPTY()).variant(ListVariant::Rows).size(Size::Small))
                .child(button().label(if props.mine.get() == t32 { copy::TM_HERE() } else { copy::TM_JOIN() }).variant(ButtonVariant::Outline).size(Size::Small).disabled(full || props.mine.get() == t32)
                  .on_press(move || cx.emit(TeamSelectEvent::Join(t32))))
                .into_element()
            };
            let sides = dynamic(move || stack().variant(StackVariant::Row).child(side(0)).child(side(1)).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    sides
                )
                .child(
                    button().label(copy::TM_BALANCE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(TeamSelectEvent::Balance))
                )
        })
    })
}
