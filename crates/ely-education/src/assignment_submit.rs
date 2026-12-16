//! 0970 AssignmentSubmit: handing work in: the assignment, a drop area for files, the files added with their sizes, a note to the teacher, a pledge that the work is one's own, and a key that hands it in once the pledge is ticked. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, DropzoneVariant, FileListVariant, HeadingVariant, StackVariant, TextAreaVariant, button, checkbox, dropzone, file_list, heading, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AssignmentSubmit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AssignmentSubmitProps {
    /// The assignment.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The files added.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// A plate or strip drop area.
    #[prop(default)]
    pub variant: Prop<AssignmentSubmitVariant>,
}

/// The looks of [`AssignmentSubmit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AssignmentSubmitVariant {
    /// A plate.
    #[default]
    Plate,
    /// A strip.
    Strip,
}

/// What a [`AssignmentSubmit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AssignmentSubmitEvent {
    /// Files were dropped.
    #[args(files)]
    Drop(Vec<SharedString>),
    /// A file was removed.
    #[args(file)]
    Remove(u32),
    /// The work was handed in with this note.
    #[args(note)]
    Submit(String),
}

/// handing work in: the assignment, a drop area for files, the files added with their sizes, a note to the teacher, a pledge that the work is one's own, and a key that hands it in once the pledge is ticked.
#[component]
pub fn AssignmentSubmit(props: AssignmentSubmitProps, cx: Scope<AssignmentSubmitEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let note = signal(String::new());
            let pledged = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).index(copy::AS_INDEX()).variant(HeadingVariant::Section)
                )
                .child(
                    dropzone().label(copy::AS_DROP()).labels(split(copy::AS_DROP_WORDS())).accept(split(copy::AS_ACCEPT()))
                        .variant(Prop::bind(move || match props.variant.get() { AssignmentSubmitVariant::Plate => DropzoneVariant::Plate, AssignmentSubmitVariant::Strip => DropzoneVariant::Strip }))
                        .on_drop(move |f: &Vec<SharedString>| cx.emit(AssignmentSubmitEvent::Drop(f.clone())))
                )
                .child(
                    file_list().label(copy::AS_FILES()).files(props.files).sizes(props.sizes).labels(ely_nsh_base::copy::parts_n(copy::AS_FILE_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(FileListVariant::Compact)
                        .on_remove(move |i: &u32| cx.emit(AssignmentSubmitEvent::Remove(*i)))
                )
                .child(
                    text_area().label(copy::AS_NOTE()).placeholder(copy::AS_NOTE_HINT()).max(500).variant(TextAreaVariant::Grow).on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    checkbox().label(copy::AS_PLEDGE()).checked(Prop::bind(move || pledged.get())).on_change(move |v: &bool| pledged.set(*v))
                )
                .child(
                    button().label(copy::AS_SUBMIT()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !pledged.get() || props.files.with(|f| f.is_empty())))
                        .on_press(move || cx.emit(AssignmentSubmitEvent::Submit(note.get())))
                )
        })
    })
}
