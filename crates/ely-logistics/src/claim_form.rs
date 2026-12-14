//! 0804 ClaimForm: claiming for a lost or damaged shipment: the waybill, what happened, the amount claimed, a description and the supporting files, filed with a key. (compose ad5a89da)

use ely_nsh_base::{FileUploadVariant, FormVariant, NumberFieldVariant, NumberRange, TextAreaVariant, file_upload, form, number_field, segmented_control, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClaimForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClaimFormProps {
    /// The files attached.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<ClaimFormVariant>,
}

/// The looks of [`ClaimForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClaimFormVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// A bare form.
    Bare,
}

/// What a [`ClaimForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClaimFormEvent {
    /// The claim was filed: waybill, kind, amount, description.
    #[args(claim)]
    File(Vec<String>),
    /// Attaching a file was asked for.
    Attach,
}

/// claiming for a lost or damaged shipment: the waybill, what happened, the amount claimed, a description and the supporting files, filed with a key.
#[component]
pub fn ClaimForm(props: ClaimFormProps, cx: Scope<ClaimFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let waybill = signal(String::new());
            let kind = signal(0u32);
            let amount = signal(0.0f64);
            let what = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(copy::CF_TITLE()).submit(copy::CF_FILE())
                .variant(Prop::bind(move || match props.variant.get() { ClaimFormVariant::Sheet => FormVariant::Sheet, ClaimFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(ClaimFormEvent::File(vec![waybill.get(), split(copy::CF_KINDS()).get(kind.get() as usize).map(|k| k.to_string()).unwrap_or_default(), format!("{:.2}", amount.get()), what.get()])))
                .child(
                    text_field().label(copy::CF_WAYBILL()).placeholder(copy::CF_WAYBILL_HINT()).on_change(move |v: &String| waybill.set(v.clone()))
                )
                .child(
                    segmented_control().label(copy::CF_KIND()).items(split(copy::CF_KINDS())).value(Prop::bind(move || kind.get())).on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    number_field().label(copy::CF_AMOUNT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(0.0, 999999.0, 1.0)).variant(NumberFieldVariant::Currency).on_change(move |x: &f64| amount.set(*x))
                )
                .child(
                    text_area().label(copy::CF_WHAT()).placeholder(copy::CF_WHAT_HINT()).max(1000).variant(TextAreaVariant::Grow).on_change(move |v: &String| what.set(v.clone()))
                )
                .child(
                    file_upload().label(copy::CF_FILES()).files(props.files).sizes(props.sizes).limit(10485760.0).labels(ely_nsh_base::copy::parts_n(copy::CF_FILE_WORDS(), 7).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(FileUploadVariant::Field)
                        .on_choose(move || cx.emit(ClaimFormEvent::Attach))
                )
        })
    })
}
