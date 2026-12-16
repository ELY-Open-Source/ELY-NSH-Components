//! 2454 ShelterLocations: the emergency shelters: how full they are together, and each shelter as a card with its free places and address, to open. (compose 5fb7f096)

use ely_nsh_base::{CardGridVariant, ProgressBarVariant, StackVariant, card_grid, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShelterLocations`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShelterLocationsProps {
    /// The shelters.
    #[prop(default)]
    pub shelters: Prop<Vec<SharedString>>,
    /// Each shelter's address.
    #[prop(default)]
    pub addresses: Prop<Vec<SharedString>>,
    /// Each shelter's places.
    #[prop(default)]
    pub capacity: Prop<Vec<u32>>,
    /// Each shelter's places taken.
    #[prop(default)]
    pub taken: Prop<Vec<u32>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<ShelterLocationsVariant>,
}

/// The looks of [`ShelterLocations`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShelterLocationsVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`ShelterLocations`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShelterLocationsEvent {
    /// A shelter was opened.
    #[args(shelter)]
    Open(u32),
}

/// the emergency shelters: how full they are together, and each shelter as a card with its free places and address, to open.
#[component]
pub fn ShelterLocations(props: ShelterLocationsProps, cx: Scope<ShelterLocationsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let sum = |v: &Vec<u32>| v.iter().sum::<u32>() as f64;
            let meta = move || props.shelters.with(|s| (0..s.len()).map(|i| { let cap = props.capacity.with(|c| c.get(i).copied().unwrap_or(0)); let t = props.taken.with(|t| t.get(i).copied().unwrap_or(0)); SharedString::from(copy::SL_META().replace("{free}", &cap.saturating_sub(t).to_string()).replace("{address}", &props.addresses.with(|a| a.get(i).cloned().unwrap_or_default()))) }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::SL_FULL()).value(Prop::bind(move || props.taken.with(sum) / props.capacity.with(sum).max(1.0) * 100.0)).format(copy::SL_FORMAT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    card_grid().label(copy::SL_TITLE()).titles(props.shelters).meta(Prop::bind(meta))
                        .variant(Prop::bind(move || match props.variant.get() { ShelterLocationsVariant::Grid => CardGridVariant::Grid, ShelterLocationsVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(ShelterLocationsEvent::Open(*i)))
                )
        })
    })
}
