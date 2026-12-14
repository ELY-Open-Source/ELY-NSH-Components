//! 1123 BrandingSettings: a workspace's look: the logo uploaded in a frame, the accent color picked, and a card that previews the name with that color's code. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, CardVariant, ColorPickerVariant, ImageUploaderVariant, StackVariant, button, card, color_picker, image_uploader, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BrandingSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BrandingSettingsProps {
    /// The workspace name shown in the preview.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The logo; empty leaves the frame empty.
    #[prop(default)]
    pub logo: Prop<SharedString>,
    /// The logo's upload share, 0 to 1; none when nothing uploads.
    #[prop(default)]
    pub progress: Prop<Option<f64>>,
    /// The accent color.
    #[prop(default)]
    pub color: Prop<SharedString>,
    /// A full or compact picker.
    #[prop(default)]
    pub variant: Prop<BrandingSettingsVariant>,
}

/// The looks of [`BrandingSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BrandingSettingsVariant {
    /// A full picker.
    #[default]
    Panel,
    /// A compact picker.
    Compact,
}

/// What a [`BrandingSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrandingSettingsEvent {
    /// Choosing a logo was asked for.
    Upload,
    /// The logo was removed.
    Remove,
    /// The accent was saved.
    #[args(color)]
    Save(String),
}

/// a workspace's look: the logo uploaded in a frame, the accent color picked, and a card that previews the name with that color's code.
#[component]
pub fn BrandingSettings(props: BrandingSettingsProps, cx: Scope<BrandingSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let color = signal(None::<String>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let now = move || color.get().unwrap_or_else(|| props.color.get().to_string());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            image_uploader().label(copy::BR_LOGO()).src(props.logo).progress(props.progress).labels(split(copy::BR_LOGO_WORDS())).variant(ImageUploaderVariant::Square)
                                .on_choose(move || cx.emit(BrandingSettingsEvent::Upload)).on_remove(move || cx.emit(BrandingSettingsEvent::Remove))
                        )
                        .child(
                            color_picker().label(copy::BR_ACCENT()).value(props.color).labels(split(copy::BR_COLOR_WORDS()))
                                .variant(Prop::bind(move || match props.variant.get() { BrandingSettingsVariant::Panel => ColorPickerVariant::Panel, BrandingSettingsVariant::Compact => ColorPickerVariant::Compact }))
                                .on_change(move |v: &String| color.set(Some(v.clone())))
                        )
                )
                .child(
                    card().title(props.name).body(copy::BR_PREVIEW()).meta(Prop::bind(move || SharedString::from(now()))).variant(CardVariant::Rail)
                )
                .child(
                    button().label(copy::BR_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(BrandingSettingsEvent::Save(now())))
                )
        })
    })
}
