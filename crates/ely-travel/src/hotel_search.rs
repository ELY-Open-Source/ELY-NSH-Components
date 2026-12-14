//! 1793 HotelSearch: searching stays: a search bar over city, hotel or landmark with recent searches, the stay's dates, and the star ratings to show. (compose f117ead0)

use ely_nsh_base::{ChipSelectVariant, DatePickerVariant, SearchBarEvent, SearchBarVariant, Size, StackVariant, chip_select, date_picker, search_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HotelSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HotelSearchProps {
    /// Recent searches.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// Check-in and check-out, `start/end`.
    #[prop(default)]
    pub dates: Prop<SharedString>,
    /// A docked or inset bar.
    #[prop(default)]
    pub variant: Prop<HotelSearchVariant>,
}

/// The looks of [`HotelSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HotelSearchVariant {
    /// A docked bar.
    #[default]
    Docked,
    /// An inset bar.
    Inset,
}

/// What a [`HotelSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HotelSearchEvent {
    /// A search was sent.
    #[args(query)]
    Search(String),
}

/// searching stays: a search bar over city, hotel or landmark with recent searches, the stay's dates, and the star ratings to show.
#[component]
pub fn HotelSearch(props: HotelSearchProps, cx: Scope<HotelSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    search_bar().placeholder(copy::HS_PLACEHOLDER()).scopes(split(copy::HS_SCOPES())).scope_label(copy::HS_SCOPE()).submit(copy::HS_SUBMIT()).recent_heading(copy::HS_RECENT()).recent(props.recent).clear(copy::HS_CLEAR())
                        .variant(Prop::bind(move || match props.variant.get() { HotelSearchVariant::Docked => SearchBarVariant::Docked, HotelSearchVariant::Inset => SearchBarVariant::Inset }))
                        .on_search(move |e: &SearchBarEvent| { let SearchBarEvent::Search(_, q) = e; cx.emit(HotelSearchEvent::Search(q.clone())) })
                )
                .child(
                    date_picker().label(copy::HS_STAY()).value(props.dates).keys(split(copy::HS_KEYS())).weekdays(split(copy::HS_WEEKDAYS())).months(split(copy::HS_MONTHS())).variant(DatePickerVariant::Range)
                )
                .child(
                    chip_select().label(copy::HS_STARS()).items(split(copy::HS_STAR_LIST())).variant(ChipSelectVariant::Outline).size(Size::Small)
                )
        })
    })
}
