//! 1786 FlightSearch: searching flights: return, one way or multi-city, the airports from and to with a swap key, the dates, travellers and cabin, and a search key. (compose cd2e5442)

use ely_nsh_base::{ButtonVariant, DatePickerVariant, DropdownMenuVariant, IconButtonVariant, IconGlyph, NumberFieldVariant, NumberRange, PanelVariant, SegmentedControlVariant, SelectItem, Size, StackVariant, button, combobox, date_picker, dropdown_menu, icon_button, number_field, panel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FlightSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FlightSearchProps {
    /// The airports to pick from.
    #[prop(default)]
    pub airports: Prop<Vec<SharedString>>,
    /// The dates, `start/end`.
    #[prop(default)]
    pub dates: Prop<SharedString>,
    /// Ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<FlightSearchVariant>,
}

/// The looks of [`FlightSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlightSearchVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`FlightSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FlightSearchEvent {
    /// Search was pressed: `from > to`.
    #[args(route)]
    Search(String),
}

/// searching flights: return, one way or multi-city, the airports from and to with a swap key, the dates, travellers and cabin, and a search key.
#[component]
pub fn FlightSearch(props: FlightSearchProps, cx: Scope<FlightSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let from = signal(0usize);
            let to = signal(1usize);
            let cabin = signal(0u32);
            let items = move || props.airports.with(|a| a.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let name = move |i: usize| props.airports.with(|a| a.get(i).map(|s| s.to_string()).unwrap_or_default());
            panel().title(copy::FS_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { FlightSearchVariant::Ruled => PanelVariant::Ruled, FlightSearchVariant::Inset => PanelVariant::Inset }))
                .child(
                    segmented_control().label(copy::FS_TRIP()).items(split(copy::FS_TRIPS())).value(0u32).variant(SegmentedControlVariant::Outline).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            combobox().label(copy::FS_FROM()).items(Prop::bind(items)).value(Prop::bind(move || Some(SharedString::from(from.get().to_string())))).placeholder(copy::FS_FROM_HINT()).empty(copy::FS_NONE())
                                .on_change(move |v: &String| from.set(v.parse().unwrap_or(0)))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Turn).label(copy::FS_SWAP()).variant(IconButtonVariant::Outline).on_press(move || { let a = from.get_untracked(); from.set(to.get_untracked()); to.set(a) })
                        )
                        .child(
                            combobox().label(copy::FS_TO()).items(Prop::bind(items)).value(Prop::bind(move || Some(SharedString::from(to.get().to_string())))).placeholder(copy::FS_TO_HINT()).empty(copy::FS_NONE())
                                .on_change(move |v: &String| to.set(v.parse().unwrap_or(0)))
                        )
                )
                .child(
                    date_picker().label(copy::FS_DATES()).value(props.dates).keys(split(copy::FS_KEYS())).weekdays(split(copy::FS_WEEKDAYS())).months(split(copy::FS_MONTHS())).variant(DatePickerVariant::Range)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::FS_TRAVELLERS()).value(1.0).range(NumberRange::new(1.0, 9.0, 1.0)).units(split(copy::FS_PEOPLE())).variant(NumberFieldVariant::Stepper)
                        )
                        .child(
                            dropdown_menu().label(copy::FS_CABIN()).trigger(copy::FS_CABIN_KEY()).items(split(copy::FS_CABINS())).value(Prop::bind(move || cabin.get())).checked(copy::FS_CHECKED()).variant(DropdownMenuVariant::Field)
                                .on_change(move |i: &u32| cabin.set(*i))
                        )
                )
                .child(
                    button().label(copy::FS_SEARCH()).variant(ButtonVariant::Primary).size(Size::Large).on_press(move || cx.emit(FlightSearchEvent::Search(format!("{} > {}", name(from.get_untracked()), name(to.get_untracked())))))
                )
        })
    })
}
