//! 1380 ExportDialog: a dialog to bounce the song to a file: the file name, the format, the bit depth, and export and cancel keys. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, RadioGroupVariant, Size, StackVariant, button, dialog, radio_group, segmented_control, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExportDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExportDialogProps {
    /// Shown.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The file name to start from.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The file formats.
    #[prop(default)]
    pub formats: Prop<Vec<SharedString>>,
    /// The bit depths.
    #[prop(default)]
    pub depths: Prop<Vec<SharedString>>,
    /// List or card formats.
    #[prop(default)]
    pub variant: Prop<ExportDialogVariant>,
}

/// The looks of [`ExportDialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExportDialogVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`ExportDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExportDialogEvent {
    /// Export was pressed.
    #[args(name, format, depth)]
    Export(String, u32, u32),
    /// The dialog was closed.
    Cancel,
}

/// a dialog to bounce the song to a file: the file name, the format, the bit depth, and export and cancel keys.
#[component]
pub fn ExportDialog(props: ExportDialogProps, cx: Scope<ExportDialogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let file = signal(props.name.get_untracked().to_string());
            effect(move || file.set(props.name.get().to_string()));
            let format = signal(0u32);
            let depth = signal(0u32);
            dialog().open(props.open).title(copy::EX_TITLE()).size(Size::Small).on_close(move || cx.emit(ExportDialogEvent::Cancel))
                .child(
                    text_field().label(copy::EX_NAME()).value(props.name).placeholder(copy::EX_NAME_HINT()).size(Size::Small).on_change(move |v: &String| file.set(v.clone()))
                )
                .child(
                    radio_group().label(copy::EX_FORMAT()).items(props.formats).value(Prop::bind(move || format.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ExportDialogVariant::List => RadioGroupVariant::List, ExportDialogVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| format.set(*i))
                )
                .child(
                    segmented_control().label(copy::EX_DEPTH()).items(props.depths).value(Prop::bind(move || depth.get())).size(Size::Small).on_change(move |i: &u32| depth.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::EX_CANCEL()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(ExportDialogEvent::Cancel))
                        )
                        .child(
                            button().label(copy::EX_GO()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ExportDialogEvent::Export(file.get(), format.get(), depth.get())))
                        )
                )
        })
    })
}
