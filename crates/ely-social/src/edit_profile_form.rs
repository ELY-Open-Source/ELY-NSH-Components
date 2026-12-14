//! 1889 EditProfileForm: the form that edits a profile: name, handle, a bio with its count, and a website, with save and reset keys. (compose 514165b9)

use ely_nsh_base::{FormVariant, TextAreaVariant, TextFieldVariant, form, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EditProfileForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EditProfileFormProps {
    /// The name as it stands.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The handle as it stands.
    #[prop(default)]
    pub handle: Prop<SharedString>,
    /// The bio as it stands.
    #[prop(default)]
    pub bio: Prop<SharedString>,
    /// The website as it stands.
    #[prop(default)]
    pub website: Prop<SharedString>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<EditProfileFormVariant>,
}

/// The looks of [`EditProfileForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EditProfileFormVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`EditProfileForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EditProfileFormEvent {
    /// The form was saved: name, handle, bio, website.
    #[args(fields)]
    Save(Vec<String>),
}

/// the form that edits a profile: name, handle, a bio with its count, and a website, with save and reset keys.
#[component]
pub fn EditProfileForm(props: EditProfileFormProps, cx: Scope<EditProfileFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(props.name.get_untracked());
            let handle = signal(props.handle.get_untracked());
            let bio = signal(props.bio.get_untracked());
            let site = signal(props.website.get_untracked());
            form().title(copy::EP_TITLE()).submit(copy::EP_SAVE()).reset(copy::EP_RESET())
                .invalid(Prop::bind(move || name.with(|n| n.trim().is_empty())))
                .message(Prop::bind(move || SharedString::from(if name.with(|n| n.trim().is_empty()) { copy::EP_NEED_NAME() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { EditProfileFormVariant::Sheet => FormVariant::Sheet, EditProfileFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(EditProfileFormEvent::Save(vec![name.get_untracked().to_string(), handle.get_untracked().to_string(), bio.get_untracked().to_string(), site.get_untracked().to_string()])))
                .on_reset(move || { name.set(props.name.get_untracked()); handle.set(props.handle.get_untracked()); bio.set(props.bio.get_untracked()); site.set(props.website.get_untracked()) })
                .child(
                    text_field().label(copy::EP_NAME()).value(name).on_change(move |v: &String| name.set(v.clone().into()))
                )
                .child(
                    text_field().label(copy::EP_HANDLE()).hint(copy::EP_HANDLE_HINT()).value(handle).on_change(move |v: &String| handle.set(v.clone().into()))
                )
                .child(
                    text_area().label(copy::EP_BIO()).value(bio).max(160u32).variant(TextAreaVariant::Grow).on_change(move |v: &String| bio.set(v.clone().into()))
                )
                .child(
                    text_field().label(copy::EP_WEBSITE()).value(site).variant(TextFieldVariant::Url).on_change(move |v: &String| site.set(v.clone().into()))
                )
        })
    })
}
