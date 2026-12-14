//! 0473 LanguageRegionSettings: language, region, time zone and number and date formats, a live sample below showing how figures will read. (compose b5d59089)

use ely_nsh_base::{CalloutVariant, PanelVariant, SelectItem, SelectVariant, Size, callout, panel, segmented_control, select, timezone_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LanguageRegionSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LanguageRegionSettingsProps {
    /// Language names.
    #[prop(default)]
    pub languages: Prop<Vec<SharedString>>,
    /// Region names.
    #[prop(default)]
    pub regions: Prop<Vec<SharedString>>,
    /// Time zones: name and UTC offset.
    #[prop(default)]
    pub zones: Prop<Vec<Vec<SharedString>>>,
    /// Outline or quiet fields.
    #[prop(default)]
    pub variant: Prop<LanguageRegionSettingsVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`LanguageRegionSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LanguageRegionSettingsVariant {
    /// Outlined fields.
    #[default]
    Outline,
    /// Quiet fields.
    Quiet,
}

/// What a [`LanguageRegionSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LanguageRegionSettingsEvent {
    /// A setting changed: language, region, zone, number or date format.
    #[args(setting, value)]
    Change(u32, SharedString),
}

/// language, region, time zone and number and date formats, a live sample below showing how figures will read.
#[component]
pub fn LanguageRegionSettings(props: LanguageRegionSettingsProps, cx: Scope<LanguageRegionSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let numbers = signal(0u32);
            let dates = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = |list: Vec<SharedString>| list.into_iter().map(|t| SelectItem::new(t.clone(), t)).collect::<Vec<_>>();
            let look = move || match props.variant.get() { LanguageRegionSettingsVariant::Outline => SelectVariant::Outline, LanguageRegionSettingsVariant::Quiet => SelectVariant::Quiet };
            let sample = move || copy::LR2_SAMPLE().replace("{number}", &ely_nsh_base::copy::part(copy::LR2_NUMBER_SAMPLES(), numbers.get() as usize)).replace("{date}", &ely_nsh_base::copy::part(copy::LR2_DATE_SAMPLES(), dates.get() as usize));
            panel().title(copy::LR2_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    select().label(copy::LR2_LANGUAGE()).items(Prop::bind(move || items(props.languages.get()))).placeholder(copy::LR2_PICK()).variant(Prop::bind(look)).size(props.size)
                        .on_change(move |v: &String| cx.emit(LanguageRegionSettingsEvent::Change(0, v.clone().into())))
                )
                .child(
                    select().label(copy::LR2_REGION()).items(Prop::bind(move || items(props.regions.get()))).placeholder(copy::LR2_PICK()).variant(Prop::bind(look)).size(props.size)
                        .on_change(move |v: &String| cx.emit(LanguageRegionSettingsEvent::Change(1, v.clone().into())))
                )
                .child(
                    timezone_picker().label(copy::LR2_ZONE()).zones(props.zones).placeholder(copy::LR2_PICK()).clear(copy::LR2_CLEAR()).size(props.size)
                        .on_change(move |v: &String| cx.emit(LanguageRegionSettingsEvent::Change(2, v.clone().into())))
                )
                .child(
                    segmented_control().label(copy::LR2_NUMBERS()).items(split(copy::LR2_NUMBER_SAMPLES())).value(Prop::bind(move || numbers.get())).size(props.size)
                        .on_change(move |i: &u32| { numbers.set(*i); cx.emit(LanguageRegionSettingsEvent::Change(3, i.to_string().into())); })
                )
                .child(
                    segmented_control().label(copy::LR2_DATES()).items(split(copy::LR2_DATE_SAMPLES())).value(Prop::bind(move || dates.get())).size(props.size)
                        .on_change(move |i: &u32| { dates.set(*i); cx.emit(LanguageRegionSettingsEvent::Change(4, i.to_string().into())); })
                )
                .child(
                    callout().title(copy::LR2_PREVIEW()).body(Prop::bind(move || SharedString::from(sample()))).variant(CalloutVariant::Note)
                )
        })
    })
}
