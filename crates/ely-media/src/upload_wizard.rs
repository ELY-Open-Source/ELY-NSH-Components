//! 2014 UploadWizard: uploading a video in steps: drop the file, add the details, pick who sees it, then publish, the step track over each step. (compose 91068e5b)

use ely_nsh_base::{DescriptionListVariant, DropzoneVariant, FormWizardVariant, SegmentedControlVariant, description_list, dropzone, form_wizard, segmented_control, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UploadWizard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UploadWizardProps {
    /// The step shown.
    #[prop(default)]
    pub step: Prop<u32>,
    /// The file dropped; empty until one is.
    #[prop(default)]
    pub file: Prop<SharedString>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<UploadWizardVariant>,
}

/// The looks of [`UploadWizard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UploadWizardVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered.
    Numbered,
}

/// What a [`UploadWizard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UploadWizardEvent {
    /// Files were dropped.
    #[args(files)]
    Drop(Vec<SharedString>),
    /// The step changed.
    #[args(step)]
    Step(u32),
    /// The upload was published.
    Publish,
}

/// uploading a video in steps: drop the file, add the details, pick who sees it, then publish, the step track over each step.
#[component]
pub fn UploadWizard(props: UploadWizardProps, cx: Scope<UploadWizardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.step.get_untracked());
            effect(move || at.set(props.step.get()));
            let title = signal(SharedString::default());
            let seen = signal(0u32);
            let pane = dynamic(move || match at.get() {
              0 => dropzone().label(copy::UW_DROP()).labels(split(copy::UW_DROP_WORDS())).accept(split(copy::UW_TYPES())).variant(DropzoneVariant::Plate)
                .on_drop(move |f: &Vec<SharedString>| cx.emit(UploadWizardEvent::Drop(f.clone()))).into_element(),
              1 => text_field().label(copy::UW_TITLE()).placeholder(props.file.get()).value(title.get()).on_change(move |v: &String| title.set(v.clone().into())).into_element(),
              2 => segmented_control().label(copy::UW_AUDIENCE()).items(split(copy::UW_AUDIENCES())).value(seen.get()).variant(SegmentedControlVariant::Outline).on_change(move |i: &u32| seen.set(*i)).into_element(),
              _ => description_list().title(copy::UW_REVIEW()).terms(split(copy::UW_TERMS())).details(vec![props.file.get(), title.get(), split(copy::UW_AUDIENCES()).get(seen.get() as usize).cloned().unwrap_or_default()]).variant(DescriptionListVariant::Rows).into_element(),
            });
            form_wizard().steps(split(copy::UW_STEPS())).value(Prop::bind(move || at.get())).next(copy::UW_NEXT()).back(copy::UW_BACK()).finish(copy::UW_PUBLISH()).step_label(copy::UW_STEP())
                .variant(Prop::bind(move || match props.variant.get() { UploadWizardVariant::Stops => FormWizardVariant::Stops, UploadWizardVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| { at.set(*i); cx.emit(UploadWizardEvent::Step(*i)) })
                .on_finish(move || cx.emit(UploadWizardEvent::Publish))
                .child(
                    pane
                )
        })
    })
}
