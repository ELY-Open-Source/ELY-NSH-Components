//! 2135 LoadoutSelect: the gear to take in: a tab for each slot, the choices for that slot as cards with what they do, the chosen one's damage, range and handling compared on bars, and an equip key. (compose d6285785)

use ely_nsh_base::{ButtonVariant, ProgressBarVariant, RadioGroupVariant, Size, StackVariant, TabsVariant, button, progress_bar, radio_group, stack, tabs};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoadoutSelect`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoadoutSelectProps {
    /// Each slot's choices.
    #[prop(default)]
    pub choices: Prop<Vec<Vec<SharedString>>>,
    /// What each choice does.
    #[prop(default)]
    pub notes: Prop<Vec<Vec<SharedString>>>,
    /// Each choice's damage, range and handling, 0 to 100.
    #[prop(default)]
    pub stats: Prop<Vec<Vec<Vec<f64>>>>,
    /// Underline or folder tabs.
    #[prop(default)]
    pub variant: Prop<LoadoutSelectVariant>,
}

/// The looks of [`LoadoutSelect`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoadoutSelectVariant {
    /// Underline tabs.
    #[default]
    Underline,
    /// Folder tabs.
    Folder,
}

/// What a [`LoadoutSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoadoutSelectEvent {
    /// A choice was equipped in a slot.
    #[args(slot, choice)]
    Equip(u32, u32),
}

/// the gear to take in: a tab for each slot, the choices for that slot as cards with what they do, the chosen one's damage, range and handling compared on bars, and an equip key.
#[component]
pub fn LoadoutSelect(props: LoadoutSelectProps, cx: Scope<LoadoutSelectEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let slot = signal(0u32);
            let pick = signal(0u32);
            let bars = dynamic(move || stack().variant(StackVariant::Column).children(ely_nsh_base::copy::parts(copy::LO_STATS()).into_iter().enumerate().map(|(k, n)| {
              let v = props.stats.with(|s| s.get(slot.get() as usize).and_then(|c| c.get(pick.get() as usize)).and_then(|x| x.get(k)).copied().unwrap_or(0.0));
              progress_bar().label(SharedString::from(n)).value(v).format(copy::LO_VALUE()).variant(ProgressBarVariant::Cells).size(Size::Small).into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    tabs().label(copy::LO_TITLE()).tabs(split(copy::LO_SLOTS())).panels(split(copy::LO_SLOT_HINTS())).current(Prop::bind(move || slot.get()))
                        .variant(Prop::bind(move || match props.variant.get() { LoadoutSelectVariant::Underline => TabsVariant::Underline, LoadoutSelectVariant::Folder => TabsVariant::Folder }))
                        .on_change(move |i: &u32| { slot.set(*i); pick.set(0) })
                )
                .child(
                    radio_group().label(copy::LO_CHOICE()).size(Size::Small).variant(RadioGroupVariant::Card).value(Prop::bind(move || pick.get()))
                        .items(Prop::bind(move || props.choices.with(|c| c.get(slot.get() as usize).cloned().unwrap_or_default())))
                        .hints(Prop::bind(move || props.notes.with(|c| c.get(slot.get() as usize).cloned().unwrap_or_default())))
                        .on_change(move |i: &u32| pick.set(*i))
                )
                .child(
                    bars
                )
                .child(
                    button().label(copy::LO_EQUIP()).variant(ButtonVariant::Primary).on_press(move || cx.emit(LoadoutSelectEvent::Equip(slot.get_untracked(), pick.get_untracked())))
                )
        })
    })
}
