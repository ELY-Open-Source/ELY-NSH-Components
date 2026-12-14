//! 2093 SaveSlots: the save slots: each with its shot, the place, time played and when it was saved, a load key and a delete that asks first; empty slots offer a new game. (compose d6285785)

use ely_nsh_base::{ButtonVariant, HeadingVariant, Size, StackVariant, ThumbnailVariant, button, heading, inline_confirm, label, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SaveSlots`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SaveSlotsProps {
    /// Each slot's screenshot; empty for an empty slot.
    #[prop(default)]
    pub shots: Prop<Vec<SharedString>>,
    /// Where each save stands.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Time played in each.
    #[prop(default)]
    pub played: Prop<Vec<SharedString>>,
    /// When each was saved.
    #[prop(default)]
    pub saved: Prop<Vec<SharedString>>,
    /// Framed or film shots.
    #[prop(default)]
    pub variant: Prop<SaveSlotsVariant>,
}

/// The looks of [`SaveSlots`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SaveSlotsVariant {
    /// Framed shots.
    #[default]
    Frame,
    /// Film shots.
    Film,
}

/// What a [`SaveSlots`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SaveSlotsEvent {
    /// A slot was loaded.
    #[args(slot)]
    Load(u32),
    /// A slot was deleted.
    #[args(slot)]
    Delete(u32),
    /// A new game was started in an empty slot.
    #[args(slot)]
    New(u32),
}

/// the save slots: each with its shot, the place, time played and when it was saved, a load key and a delete that asks first; empty slots offer a new game.
#[component]
pub fn SaveSlots(props: SaveSlotsProps, cx: Scope<SaveSlotsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = |v: Prop<Vec<SharedString>>, i: usize| v.with(|l| l.get(i).cloned().unwrap_or_default());
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.shots.get().into_iter().enumerate().map(move |(i, shot)| { let n = i as u32;
              let slot = SharedString::from(copy::SS_SLOT().replace("{n}", &(i + 1).to_string()));
              if shot.is_empty() {
                stack().variant(StackVariant::Row)
                  .child(label().text(slot).note(copy::SS_EMPTY()))
                  .child(button().label(copy::SS_NEW()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(SaveSlotsEvent::New(n)))).into_element()
              } else {
                stack().variant(StackVariant::Row)
                  .child(thumbnail().src(shot).label(slot.clone()).duration(at(props.played, i)).announce(copy::SS_ANNOUNCE()).size(Size::Small)
                    .variant(match props.variant.get() { SaveSlotsVariant::Frame => ThumbnailVariant::Frame, SaveSlotsVariant::Film => ThumbnailVariant::Film }))
                  .child(label().text(at(props.places, i)).note(SharedString::from(copy::SS_SAVED().replace("{time}", &at(props.saved, i)))))
                  .child(button().label(copy::SS_LOAD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(SaveSlotsEvent::Load(n))))
                  .child(inline_confirm().action(copy::SS_DELETE()).prompt(copy::SS_SURE()).confirm(copy::SS_YES()).cancel(copy::SS_NO()).done(copy::SS_GONE()).size(Size::Small).on_confirm(move || cx.emit(SaveSlotsEvent::Delete(n)))).into_element()
              }
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SS_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
        })
    })
}
