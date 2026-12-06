//! FileUpload: Choose files opens the system's open dialog, and files dropped on it are taken too; Dropzone and ImageUploader are its looks.

use nsh_base::theme;
use nsh_core::{
    element::{FileDropEvent, ImageSrc, ResizeMode},
    file_dialog::{FileFilter, OpenDialog},
    prelude::*,
};

use super::{
    adapt::touch_target,
    button::{ButtonVariant, button},
    glyph::{Glyph, paint},
    resolve,
    tokens::{LINE, RADIUS, RADIUS_LARGE, SPACE, SPACE_SMALL, Size, focus_ring},
    typography::{body, label},
};
use crate::{
    alias, copy,
    headless::{
        files::{accepted, name_of},
        motion::QUICK_MS,
    },
};

/// The look of a [`FileUpload`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FileUploadVariant {
    /// The label over a Choose files button.
    #[default]
    Default,
    /// A hairline area that takes dropped files and opens the dialog when pressed.
    Dropzone,
    /// A square tile showing the picked image, or a plus until there is one.
    Image,
}

/// The props of [`FileUpload`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileUploadProps {
    /// What is uploaded, uppercased above it; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Extensions taken, without dots; empty takes every file.
    #[prop(default)]
    pub accept: Prop<Vec<SharedString>>,
    /// More than one file at a time.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// The image the Image look shows; the app owns it.
    #[prop(default)]
    pub preview: Prop<Option<ImageSrc>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FileUploadVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Takes nothing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`FileUpload`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileUploadEvent {
    /// Files were picked or dropped: their paths or `file:` URLs, the accepted ones only.
    Pick(Vec<SharedString>),
}

/// Splits picked or dropped files into the accepted ones, the count refused by type, and the count past the one file taken unless `multiple`.
pub fn sort_files(
    files: Vec<String>,
    accept: &[String],
    multiple: bool,
) -> (Vec<String>, usize, usize) {
    let all = files.len();
    let mut taken: Vec<String> = files
        .into_iter()
        .filter(|f| accepted(&name_of(f), accept))
        .collect();
    let refused = all - taken.len();
    let extra = if multiple {
        0
    } else {
        taken.len().saturating_sub(1)
    };
    taken.truncate(taken.len() - extra);
    (taken, refused, extra)
}

fn tile_size(size: Size) -> f32 {
    match size {
        Size::Small => 96.0,
        Size::Default => 128.0,
        Size::Large => 160.0,
    }
}

/// Picking runs in a task; a platform without an open dialog (iOS, Android, the web in NSH 0.4.0) shows its error (A72).
#[component]
pub fn FileUpload(props: FileUploadProps, cx: Scope<FileUploadEvent>) -> impl IntoElement {
    let note = signal(SharedString::default());
    let name = move || {
        let given = props.label.get();
        if given.is_empty() {
            SharedString::from(copy::UPLOAD_LABEL)
        } else {
            given
        }
    };
    let accept = move || {
        props
            .accept
            .with(|a| a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    };
    let take = move |files: Vec<String>| {
        let (taken, refused, extra) = sort_files(files, &accept(), props.multiple.get_untracked());
        let notes: Vec<String> = [(refused, copy::FILE_REJECTED), (extra, copy::FILE_EXTRA)]
            .into_iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, line)| line.replace("{n}", &n.to_string()))
            .collect();
        note.set(notes.join("\n").into());
        if !taken.is_empty() {
            cx.emit(FileUploadEvent::Pick(
                taken.into_iter().map(SharedString::from).collect(),
            ));
        }
    };
    let choose = move || {
        if props.disabled.get_untracked() {
            return;
        }
        let mut dialog = OpenDialog::files().multiple(props.multiple.get_untracked());
        let extensions = accept();
        if !extensions.is_empty() {
            dialog = dialog.filter(FileFilter::new(
                props.label.get_untracked().to_string(),
                extensions,
            ));
        }
        spawn(async move {
            match pick_paths(dialog).await {
                Ok(Some(paths)) => {
                    take(paths.into_iter().map(|p| p.display().to_string()).collect())
                }
                Ok(None) => {}
                Err(error) => {
                    log::error!(target: "ely_nsh::file_upload", "the open dialog failed: {error}");
                    note.set(copy::FILE_PICK_FAILED.replace("{error}", &error).into());
                }
            }
        });
    };
    let dropped = move |e: &FileDropEvent| {
        if !props.disabled.get_untracked() {
            take(e.uris.clone());
        }
    };
    let variant = props.variant.get_untracked();
    let note_text = when(
        move || !note.with(|n| n.is_empty()),
        move || body(move || note.get()).text_color(move || theme().primary),
    );
    let area = match variant {
        FileUploadVariant::Default => view()
            .flex_col()
            .items_start()
            .gap(SPACE_SMALL)
            .child(label(props.label))
            .child(
                button()
                    .label(SharedString::from(copy::FILE_CHOOSE))
                    .variant(ButtonVariant::Default)
                    .size(props.size)
                    .disabled(props.disabled)
                    .on_press(choose),
            ),
        FileUploadVariant::Dropzone => touch_target(
            view()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(SPACE_SMALL)
                .min_h(px(160.0))
                .p(SPACE)
                .rounded(RADIUS_LARGE)
                .border(LINE)
                .border_color(move || theme().border)
                .focusable(move || !props.disabled.get())
                .disabled(props.disabled)
                .role(AccessibilityRole::Button)
                .label(name)
                .on_press(choose)
                .transition_colors()
                .duration(QUICK_MS)
                .hover(|s| s.bg(move || theme().muted))
                .focus(focus_ring)
                .child(label(props.label))
                .child(body(SharedString::from(if cfg!(target_arch = "wasm32") {
                    copy::FILE_CHOOSE
                } else {
                    copy::FILE_DROP
                }))),
        ),
        FileUploadVariant::Image => {
            let side = px(tile_size(props.size.get_untracked()));
            view()
                .flex_col()
                .gap(SPACE_SMALL)
                .child(label(props.label))
                .child(
                    view()
                        .w(side)
                        .h(side)
                        .items_center()
                        .justify_center()
                        .overflow_hidden()
                        .rounded(RADIUS)
                        .border(LINE)
                        .border_color(move || theme().border)
                        .focusable(move || !props.disabled.get())
                        .disabled(props.disabled)
                        .role(AccessibilityRole::Button)
                        .label(move || {
                            let name = props.label.get();
                            if name.is_empty() {
                                SharedString::from(copy::FILE_IMAGE_ADD)
                            } else {
                                name
                            }
                        })
                        .on_press(choose)
                        .transition_colors()
                        .duration(QUICK_MS)
                        .hover(|s| s.bg(move || theme().muted))
                        .focus(focus_ring)
                        .child(when(
                            move || props.preview.with(Option::is_none),
                            || {
                                canvas(|| {
                                    paint(Glyph::Plus, 24.0, resolve(theme().muted_foreground))
                                })
                                .w(px(24.0))
                                .h(px(24.0))
                            },
                        ))
                        .child(dynamic(move || {
                            props.preview.get().map(|src| {
                                image(src)
                                    .w_full()
                                    .h_full()
                                    .object_fit(ResizeMode::Cover)
                                    .accessibility_elements_hidden(true)
                            })
                        })),
                )
        }
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .opacity(move || if props.disabled.get() { 0.5_f32 } else { 1.0 })
        .on_file_drop(dropped)
        .child(area)
        .child(note_text)
}

alias!(
    FileUpload,
    FileUploadVariant::Dropzone,
    #[doc = "A hairline area files are dropped on; pressed, it opens the open dialog."]
    Dropzone
);
alias!(
    FileUpload,
    FileUploadVariant::Image,
    #[doc = "A square tile that picks one image and shows it."]
    ImageUploader
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refused_files_are_counted_and_one_is_kept_unless_multiple() {
        let files = vec![
            "file:///a/kick.wav".to_string(),
            "file:///a/cover.png".to_string(),
            "file:///a/snare.WAV".to_string(),
        ];
        let wav = vec!["wav".to_string()];
        assert_eq!(
            sort_files(files.clone(), &wav, true),
            (vec![files[0].clone(), files[2].clone()], 1, 0)
        );
        assert_eq!(
            sort_files(files.clone(), &wav, false),
            (vec![files[0].clone()], 1, 1)
        );
        assert_eq!(sort_files(files.clone(), &[], true).1, 0);
        let native = vec![r"C:\Art\cover.%70ng".to_string()];
        assert_eq!(sort_files(native, &["png".to_string()], true).1, 1);
    }
}
