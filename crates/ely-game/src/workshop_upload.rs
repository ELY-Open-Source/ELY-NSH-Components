//! 2184 WorkshopUpload: sharing a creation: its title, what it is, tags, who can see it, the files to upload with their sizes, and an upload key held back until it has a title and files. (compose d6285785)

use ely_nsh_base::{ButtonVariant, FormVariant, Size, button, file_upload, form, radio_group, tag_input, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkshopUpload`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkshopUploadProps {
    /// The chosen files.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's size, in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<WorkshopUploadVariant>,
}

/// The looks of [`WorkshopUpload`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkshopUploadVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`WorkshopUpload`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WorkshopUploadEvent {
    /// Choose files was pressed.
    Choose,
    /// The upload was sent: its title and who can see it.
    #[args(title, visibility)]
    Upload(String, u32),
}

/// sharing a creation: its title, what it is, tags, who can see it, the files to upload with their sizes, and an upload key held back until it has a title and files.
#[component]
pub fn WorkshopUpload(props: WorkshopUploadProps, cx: Scope<WorkshopUploadEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let title = signal(String::new());
            let seen = signal(0u32);
            form().title(copy::WU_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { WorkshopUploadVariant::Sheet => FormVariant::Sheet, WorkshopUploadVariant::Bare => FormVariant::Bare }))
                .child(
                    text_field().label(copy::WU_NAME()).placeholder(copy::WU_NAME_HINT()).on_change(move |v: &String| title.set(v.clone()))
                )
                .child(
                    text_area().label(copy::WU_ABOUT()).placeholder(copy::WU_ABOUT_HINT())
                )
                .child(
                    tag_input().label(copy::WU_TAGS()).add(copy::WU_ADD_TAG()).placeholder(copy::WU_TAG_HINT()).remove(copy::WU_REMOVE_TAG()).size(Size::Small)
                )
                .child(
                    radio_group().label(copy::WU_SEEN()).items(split(copy::WU_SEEN_BY())).value(Prop::bind(move || seen.get())).size(Size::Small).on_change(move |i: &u32| seen.set(*i))
                )
                .child(
                    file_upload().label(copy::WU_FILES()).files(props.files).sizes(props.sizes).limit(500_000_000.0).labels(ely_nsh_base::copy::parts_n(copy::WU_FILE_WORDS(), 7).into_iter().map(SharedString::from).collect::<Vec<_>>()).on_choose(move || cx.emit(WorkshopUploadEvent::Choose))
                )
                .child(
                    button().label(copy::WU_UPLOAD()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || title.with(|t| t.is_empty()) || props.files.with(|f| f.is_empty())))
                        .on_press(move || cx.emit(WorkshopUploadEvent::Upload(title.get_untracked(), seen.get_untracked())))
                )
        })
    })
}
