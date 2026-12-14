//! 0562 CollateralForm: what secures a loan: the kind of asset, what it is, what it is worth and a photo of it. (compose 4b766c6f)

use ely_nsh_base::{FormVariant, ImageUploaderVariant, NumberFieldVariant, NumberRange, SelectItem, Size, form, image_uploader, number_field, select, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CollateralForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CollateralFormProps {
    /// The asset's photo, once chosen.
    #[prop(default)]
    pub photo: Prop<SharedString>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<CollateralFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CollateralForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CollateralFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`CollateralForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollateralFormEvent {
    /// The collateral was registered.
    #[args(kind, description, value)]
    Submit(u32, String, f64),
    /// A photo was asked for.
    Photo,
}

/// what secures a loan: the kind of asset, what it is, what it is worth and a photo of it.
#[component]
pub fn CollateralForm(props: CollateralFormProps, cx: Scope<CollateralFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(Option::<SharedString>::None);
            let about = signal(String::new());
            let worth = signal(0.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kinds = ely_nsh_base::copy::parts(copy::CO_KINDS()).into_iter().enumerate().map(|(i, k)| SelectItem::new(i.to_string(), k)).collect::<Vec<_>>();
            let missing = move || kind.with(Option::is_none) || about.with(String::is_empty) || worth.get() <= 0.0;
            form().title(copy::CO_TITLE()).submit(copy::CO_SAVE())
                .invalid(Prop::bind(missing)).message(Prop::bind(move || SharedString::from(if missing() { copy::CO_MISSING() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { CollateralFormVariant::Sheet => FormVariant::Sheet, CollateralFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(CollateralFormEvent::Submit(kind.with(|k| k.as_ref().and_then(|v| v.parse().ok()).unwrap_or_default()), about.get(), worth.get())))
                .child(
                    select().label(copy::CO_KIND()).items(kinds).value(Prop::bind(move || kind.get())).placeholder(copy::CO_KIND_PICK()).size(props.size)
                        .on_change(move |v: &String| kind.set(Some(v.clone().into())))
                )
                .child(
                    text_field().label(copy::CO_ABOUT()).placeholder(copy::CO_ABOUT_HINT()).value(Prop::bind(move || SharedString::from(about.get()))).size(props.size)
                        .on_change(move |v: &String| about.set(v.clone()))
                )
                .child(
                    number_field().label(copy::CO_WORTH()).value(Prop::bind(move || worth.get())).range(NumberRange::new(0.0, 1e9, 100.0)).variant(NumberFieldVariant::Currency).size(props.size)
                        .on_change(move |v: &f64| worth.set(*v))
                )
                .child(
                    image_uploader().label(copy::CO_PHOTO()).src(props.photo).labels(split(copy::CO_PHOTO_WORDS())).variant(ImageUploaderVariant::Wide)
                        .on_choose(move || cx.emit(CollateralFormEvent::Photo))
                )
        })
    })
}
