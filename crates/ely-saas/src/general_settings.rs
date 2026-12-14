//! 1122 GeneralSettings: a workspace's basics: its name, the address it lives at, its time zone and its language, saved with a key. (compose 3f0af7ff)

use ely_nsh_base::{FormVariant, Size, form, input_affix, segmented_control, text_field, timezone_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GeneralSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GeneralSettingsProps {
    /// The workspace name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The address slug.
    #[prop(default)]
    pub slug: Prop<SharedString>,
    /// The host the slug hangs off.
    #[prop(default)]
    pub domain: Prop<SharedString>,
    /// The time zones: a name and its UTC offset.
    #[prop(default)]
    pub zones: Prop<Vec<Vec<SharedString>>>,
    /// The time zone in force.
    #[prop(default)]
    pub zone: Prop<SharedString>,
    /// The languages.
    #[prop(default)]
    pub languages: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<GeneralSettingsVariant>,
}

/// The looks of [`GeneralSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GeneralSettingsVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`GeneralSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GeneralSettingsEvent {
    /// The settings were saved.
    #[args(name, slug, zone, language)]
    Save(String, String, String, u32),
}

/// a workspace's basics: its name, the address it lives at, its time zone and its language, saved with a key.
#[component]
pub fn GeneralSettings(props: GeneralSettingsProps, cx: Scope<GeneralSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(None::<String>);
            let slug = signal(None::<String>);
            let zone = signal(None::<String>);
            let lang = signal(0u32);
            form().title(copy::GN_TITLE()).submit(copy::GN_SAVE())
                .variant(Prop::bind(move || match props.variant.get() { GeneralSettingsVariant::Sheet => FormVariant::Sheet, GeneralSettingsVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(GeneralSettingsEvent::Save(name.get().unwrap_or_else(|| props.name.get().to_string()), slug.get().unwrap_or_else(|| props.slug.get().to_string()), zone.get().unwrap_or_else(|| props.zone.get().to_string()), lang.get())))
                .child(
                    text_field().label(copy::GN_NAME()).value(props.name).size(Size::Small).on_change(move |v: &String| name.set(Some(v.clone())))
                )
                .child(
                    input_affix().label(copy::GN_ADDRESS()).value(props.slug).prefix(Prop::bind(move || SharedString::from(format!("{}/", props.domain.get())))).hint(copy::GN_ADDRESS_HINT()).size(Size::Small).on_change(move |v: &String| slug.set(Some(v.clone())))
                )
                .child(
                    timezone_picker().label(copy::GN_ZONE()).zones(props.zones).value(Prop::bind(move || Some(zone.get().map(SharedString::from).unwrap_or_else(|| props.zone.get())))).placeholder(copy::GN_ZONE_HINT()).size(Size::Small)
                        .on_change(move |v: &String| zone.set(Some(v.clone())))
                )
                .child(
                    segmented_control().label(copy::GN_LANGUAGE()).items(props.languages).value(Prop::bind(move || lang.get())).size(Size::Small).on_change(move |i: &u32| lang.set(*i))
                )
        })
    })
}
