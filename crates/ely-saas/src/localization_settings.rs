//! 1136 LocalizationSettings: how a workspace speaks and writes figures: the default language, the others offered, how dates and numbers read, and the first day of the week, with a sample line in the chosen formats. (compose ffc44666)

use ely_nsh_base::{FormVariant, SelectItem, SelectVariant, Size, TextVariant, form, multi_select, radio_group, segmented_control, select, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LocalizationSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LocalizationSettingsProps {
    /// The languages.
    #[prop(default)]
    pub languages: Prop<Vec<SharedString>>,
    /// Today written in each date format.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// A figure written in each number format.
    #[prop(default)]
    pub numbers: Prop<Vec<SharedString>>,
    /// Outlined or quiet fields.
    #[prop(default)]
    pub variant: Prop<LocalizationSettingsVariant>,
    /// The fields' height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`LocalizationSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LocalizationSettingsVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Quiet.
    Quiet,
}

/// What a [`LocalizationSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LocalizationSettingsEvent {
    /// The settings were saved.
    #[args(language, offered, date, number, week)]
    Save(u32, Vec<String>, u32, u32, u32),
}

/// how a workspace speaks and writes figures: the default language, the others offered, how dates and numbers read, and the first day of the week, with a sample line in the chosen formats.
#[component]
pub fn LocalizationSettings(props: LocalizationSettingsProps, cx: Scope<LocalizationSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let lang = signal(None::<SharedString>);
            let offered = signal(Vec::<String>::new());
            let date = signal(0u32);
            let number = signal(0u32);
            let week = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.languages.get().into_iter().enumerate().map(|(i, l)| SelectItem::new(i.to_string(), l)).collect::<Vec<_>>();
            form().title(copy::LO_TITLE()).submit(copy::LO_SAVE()).variant(FormVariant::Bare)
                .on_submit(move || cx.emit(LocalizationSettingsEvent::Save(lang.get().and_then(|v| v.parse().ok()).unwrap_or(0), offered.get(), date.get(), number.get(), week.get())))
                .child(
                    select().label(copy::LO_DEFAULT()).items(Prop::bind(items)).value(Prop::bind(move || lang.get())).placeholder(copy::LO_PICK()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { LocalizationSettingsVariant::Outline => SelectVariant::Outline, LocalizationSettingsVariant::Quiet => SelectVariant::Quiet }))
                        .on_change(move |v: &String| lang.set(Some(v.clone().into())))
                )
                .child(
                    multi_select().label(copy::LO_OFFERED()).items(Prop::bind(items)).value(Prop::bind(move || offered.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).placeholder(copy::LO_PICK()).remove(copy::LO_REMOVE()).clear(copy::LO_CLEAR()).size(props.size)
                        .on_change(move |v: &Vec<String>| offered.set(v.clone()))
                )
                .child(
                    radio_group().label(copy::LO_DATE()).items(props.dates).value(Prop::bind(move || date.get())).size(Size::Small).on_change(move |i: &u32| date.set(*i))
                )
                .child(
                    segmented_control().label(copy::LO_NUMBER()).items(props.numbers).value(Prop::bind(move || number.get())).size(Size::Small).on_change(move |i: &u32| number.set(*i))
                )
                .child(
                    segmented_control().label(copy::LO_WEEK()).items(split(copy::LO_DAYS())).value(Prop::bind(move || week.get())).size(Size::Small).on_change(move |i: &u32| week.set(*i))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::LO_SAMPLE().replace("{date}", &props.dates.with(|d| d.get(date.get() as usize).cloned().unwrap_or_default())).replace("{number}", &props.numbers.with(|n| n.get(number.get() as usize).cloned().unwrap_or_default())))))
                )
        })
    })
}
