//! 0530 DisputeChargeForm: disputing a charge: the charge listed, why it is wrong, what happened in words and the receipts attached. (compose e926d1c2)

use ely_nsh_base::{DescriptionListVariant, FileUploadVariant, FormVariant, SelectItem, TextAreaVariant, description_list, file_upload, form, select, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DisputeChargeForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DisputeChargeFormProps {
    /// Date, merchant and amount of the charge, as the caller writes them.
    #[prop(default)]
    pub charge: Prop<Vec<SharedString>>,
    /// The evidence attached.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<DisputeChargeFormVariant>,
}

/// The looks of [`DisputeChargeForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DisputeChargeFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`DisputeChargeForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DisputeChargeFormEvent {
    /// The dispute was filed.
    #[args(reason, account)]
    Submit(u32, String),
    /// Attaching evidence was asked for.
    Attach,
}

/// disputing a charge: the charge listed, why it is wrong, what happened in words and the receipts attached.
#[component]
pub fn DisputeChargeForm(props: DisputeChargeFormProps, cx: Scope<DisputeChargeFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let reason = signal(Option::<SharedString>::None);
            let story = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let reasons = ely_nsh_base::copy::parts(copy::DC_REASONS()).into_iter().enumerate().map(|(i, r)| SelectItem::new(i.to_string(), r)).collect::<Vec<_>>();
            let missing = move || reason.with(Option::is_none) || story.with(|s| s.len() < 20);
            form().title(copy::DC_TITLE()).submit(copy::DC_FILE())
                .invalid(Prop::bind(missing)).message(Prop::bind(move || SharedString::from(if missing() { copy::DC_MISSING() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { DisputeChargeFormVariant::Sheet => FormVariant::Sheet, DisputeChargeFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(DisputeChargeFormEvent::Submit(reason.with(|r| r.as_ref().and_then(|v| v.parse().ok()).unwrap_or_default()), story.get())))
                .child(
                    description_list().title(copy::DC_CHARGE()).terms(split(copy::DC_CHARGE_NAMES())).details(props.charge).variant(DescriptionListVariant::Cells)
                )
                .child(
                    select().label(copy::DC_REASON()).items(reasons).value(Prop::bind(move || reason.get())).placeholder(copy::DC_REASON_PICK())
                        .on_change(move |v: &String| reason.set(Some(v.clone().into())))
                )
                .child(
                    text_area().label(copy::DC_STORY()).placeholder(copy::DC_STORY_HINT()).max(600).variant(TextAreaVariant::Grow).value(Prop::bind(move || SharedString::from(story.get())))
                        .on_change(move |v: &String| story.set(v.clone()))
                )
                .child(
                    file_upload().label(copy::DC_EVIDENCE()).files(props.files).limit(10485760.0).labels(ely_nsh_base::copy::parts_n(copy::DC_UPLOAD(), 7).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(FileUploadVariant::Compact)
                        .on_choose(move || cx.emit(DisputeChargeFormEvent::Attach))
                )
        })
    })
}
