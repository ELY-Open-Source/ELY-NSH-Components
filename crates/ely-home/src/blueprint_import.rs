//! 1595 BlueprintImport: bring in an automation blueprint: a link to paste, or a YAML or JSON file to drop. (compose 7fde77d6)

use ely_nsh_base::{DropzoneVariant, StackVariant, TextFieldVariant, dropzone, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BlueprintImport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BlueprintImportProps {
    /// The blueprint link.
    #[prop(default)]
    pub url: Prop<SharedString>,
    /// The link was refused.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// A plate or strip drop field.
    #[prop(default)]
    pub variant: Prop<BlueprintImportVariant>,
}

/// The looks of [`BlueprintImport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BlueprintImportVariant {
    /// A plate.
    #[default]
    Plate,
    /// A strip.
    Strip,
}

/// What a [`BlueprintImport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BlueprintImportEvent {
    /// A link was submitted.
    #[args(link)]
    Url(String),
    /// Files were dropped.
    #[args(files)]
    Files(Vec<String>),
}

/// bring in an automation blueprint: a link to paste, or a YAML or JSON file to drop.
#[component]
pub fn BlueprintImport(props: BlueprintImportProps, cx: Scope<BlueprintImportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    text_field().label(copy::BI_URL()).value(props.url).placeholder(copy::BI_PLACEHOLDER()).hint(copy::BI_HINT()).invalid(props.invalid).variant(TextFieldVariant::Url)
                        .on_submit(move |t: &String| cx.emit(BlueprintImportEvent::Url(t.clone())))
                )
                .child(
                    dropzone().label(copy::BI_DROP()).labels(split(copy::BI_WORDS())).accept(split(copy::BI_ACCEPT()))
                        .variant(Prop::bind(move || match props.variant.get() { BlueprintImportVariant::Plate => DropzoneVariant::Plate, BlueprintImportVariant::Strip => DropzoneVariant::Strip }))
                        .on_drop(move |f: &Vec<SharedString>| cx.emit(BlueprintImportEvent::Files(f.iter().map(|x| x.to_string()).collect())))
                )
        })
    })
}
