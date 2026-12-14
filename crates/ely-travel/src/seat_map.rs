//! 1789 SeatMap: choosing a seat: the rows of the cabin as keys, taken seats grayed, the user's seat lit, a key to the marks, and the seat chosen named. (compose f117ead0)

use ely_nsh_base::{ChartLegendVariant, Size, StackVariant, TextVariant, ToggleChipVariant, chart_legend, stack, text, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SeatMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SeatMapProps {
    /// How many rows.
    #[prop(default)]
    pub rows: Prop<u32>,
    /// The seats taken, as `12C`.
    #[prop(default)]
    pub taken: Prop<Vec<SharedString>>,
    /// The seat chosen.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Accent or ink seats.
    #[prop(default)]
    pub variant: Prop<SeatMapVariant>,
}

/// The looks of [`SeatMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SeatMapVariant {
    /// Accent seats.
    #[default]
    Accent,
    /// Ink seats.
    Ink,
}

/// What a [`SeatMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SeatMapEvent {
    /// A seat was picked.
    #[args(seat)]
    Pick(String),
}

/// choosing a seat: the rows of the cabin as keys, taken seats grayed, the user's seat lit, a key to the marks, and the seat chosen named.
#[component]
pub fn SeatMap(props: SeatMapProps, cx: Scope<SeatMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let chosen = signal(props.value.get_untracked().to_string());
            effect(move || chosen.set(props.value.get().to_string()));
            let seats = dynamic(move || {
              let look = match props.variant.get() { SeatMapVariant::Accent => ToggleChipVariant::Accent, SeatMapVariant::Ink => ToggleChipVariant::Ink };
              let taken = props.taken.get();
              let ids = (1..=props.rows.get()).flat_map(|r| ely_nsh_base::copy::parts(copy::SM_LETTERS()).into_iter().map(move |l| format!("{r}{l}"))).collect::<Vec<_>>();
              stack().variant(StackVariant::Grid).columns(ely_nsh_base::copy::parts(copy::SM_LETTERS()).into_iter().count() as u16).children(ids.into_iter().map(|id| {
                let seat = id.clone();
                toggle_chip().label(SharedString::from(id.clone())).pressed(Prop::bind(move || chosen.with(|c| *c == id))).disabled(taken.iter().any(|t| t.as_str() == seat.as_str())).variant(look).size(Size::Small)
                  .on_change(move |_: &bool| { chosen.set(seat.clone()); cx.emit(SeatMapEvent::Pick(seat.clone())) }).into_element()
              }).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Column)
                .child(
                    chart_legend().label(copy::SM_KEY()).items(split(copy::SM_MARKS())).hidden(copy::SM_HIDDEN()).variant(ChartLegendVariant::Row)
                )
                .child(
                    seats
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::SM_PICKED().replace("{seat}", &chosen.get())))).variant(TextVariant::Muted)
                )
        })
    })
}
