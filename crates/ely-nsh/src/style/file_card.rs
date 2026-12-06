//! FileCard: one file as its extension, name, size and upload state, with Retry and Remove shown by intent.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    button::{ButtonVariant, button},
    glyph::Glyph,
    icon_button::icon_button,
    progress::progress_bar,
    tokens::{FONT_MONO, LINE, RADIUS, Size, TEXT_LABEL, focus_ring},
    typography::body,
};
use crate::{
    copy,
    headless::{
        files::size_text,
        intent::{region, secondary},
        motion::QUICK_MS,
    },
};

/// One file of a [`FileCard`] or a [`super::file_list::FileList`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct FileItem {
    /// Its name with the extension.
    pub name: SharedString,
    /// Its size in bytes; none hides it.
    pub size: Option<f64>,
    /// Upload progress from 0 to 1; none when not uploading, 1 when done.
    pub progress: Option<f64>,
    /// Why its upload failed; empty when it did not.
    pub error: SharedString,
}

/// The look of a [`FileCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FileCardVariant {
    /// A row: extension, name over size and state, actions at the end.
    #[default]
    Default,
    /// A hairline chip: extension, name and Remove.
    Compact,
}

/// The props of [`FileCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileCardProps {
    /// The file.
    #[prop(default)]
    pub file: Prop<FileItem>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FileCardVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No actions; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Its place in a list that holds the keys; alone, the card is its own Tab stop.
    #[prop(default)]
    pub row: Prop<FileRow>,
}

/// Where a [`FileCard`] sits in a list that holds the keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FileRow {
    /// Not in such a list: its own Tab stop.
    #[default]
    Alone,
    /// A row of the list.
    Idle,
    /// A row a scroll has brought near the list's middle: its actions show.
    Near,
    /// The list's active row: ringed, its actions shown.
    Active,
}

/// The events of a [`FileCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileCardEvent {
    /// The card was pressed.
    Press,
    /// Remove was pressed.
    Remove,
    /// Retry was pressed after a failed upload.
    Retry,
}

/// The extension, uppercased; none for a name without one.
pub fn extension(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_uppercase())
        .unwrap_or_default()
}

/// What screen readers say for `file`: its name, size and upload state.
pub fn spoken(file: &FileItem) -> String {
    let size = file.size.and_then(size_text).unwrap_or_default();
    let mut said = copy::FILE_ITEM
        .replace("{name}", &file.name)
        .replace("{size}", &size);
    if !file.error.is_empty() {
        said = format!("{said}, {}", file.error);
    } else if let Some(p) = file.progress {
        said = if p >= 1.0 {
            format!("{said}, {}", copy::FILE_DONE)
        } else {
            copy::FILE_PROGRESS
                .replace("{name}", &file.name)
                .replace("{n}", &format!("{:.0}", p.clamp(0.0, 1.0) * 100.0))
        };
    }
    said
}

fn text_size(size: Size) -> f32 {
    match size {
        Size::Small => 12.0,
        Size::Default => 14.0,
        Size::Large => 16.0,
    }
}

fn ext_mark(name: impl Fn() -> SharedString + Copy + 'static) -> Text {
    text(move || SharedString::from(extension(&name())))
        .font_family(FONT_MONO.family)
        .text_size(TEXT_LABEL)
        .min_w(px(32.0))
        .text_color(move || theme().muted_foreground)
}

/// A file row or chip; the parts come from base components, the row is a pressable view.
#[component]
pub fn FileCard(props: FileCardProps, cx: Scope<FileCardEvent>) -> impl IntoElement {
    let file = props.file;
    let name = move || file.with(|f| f.name.clone());
    let remove = move || {
        icon_button()
            .glyph(Glyph::Close)
            .label(move || SharedString::from(copy::FILE_REMOVE.replace("{name}", &name())))
            .size(Size::Small)
            .disabled(props.disabled)
            .on_press(move || cx.emit(FileCardEvent::Remove))
    };
    let ringed = move || props.row.get() == FileRow::Active;
    let out = move || matches!(props.row.get(), FileRow::Near | FileRow::Active);
    let own_stop = move || props.row.get() == FileRow::Alone && !props.disabled.get();
    if props.variant.get_untracked() == FileCardVariant::Compact {
        return region(view())
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .pl(px(12.0))
            .min_h(px(32.0))
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || theme().border)
            .role(AccessibilityRole::Group)
            .label(move || SharedString::from(spoken(&file.get())))
            .style_when(ringed, focus_ring)
            .child(ext_mark(name))
            .child(
                body(name)
                    .text_size(move || px(text_size(props.size.get()) - 2.0))
                    .max_w(px(200.0))
                    .truncate(),
            )
            .child(secondary(remove(), out));
    }
    let failed = move || file.with(|f| !f.error.is_empty());
    let uploading =
        move || file.with(|f| f.error.is_empty() && f.progress.is_some_and(|p| p < 1.0));
    let detail = move || {
        file.with(|f| {
            let size = f.size.and_then(size_text).unwrap_or_default();
            if !f.error.is_empty() {
                format!("{size}  {}", f.error)
            } else if f.progress.is_some_and(|p| p >= 1.0) {
                format!("{size}  {}", copy::FILE_DONE)
            } else {
                size
            }
        })
    };
    let face = view()
        .flex_row()
        .items_center()
        .gap(px(16.0))
        .py(px(12.0))
        .px(px(12.0))
        .rounded(RADIUS)
        .role(AccessibilityRole::Button)
        .focusable(own_stop)
        .disabled(props.disabled)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .label(move || SharedString::from(spoken(&file.get())))
        .on_press(move || {
            if !props.disabled.get_untracked() {
                cx.emit(FileCardEvent::Press)
            }
        })
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.bg(move || theme().muted))
        .focus(focus_ring)
        .style_when(ringed, focus_ring)
        .child(ext_mark(name))
        .child(
            view()
                .flex_col()
                .flex_1()
                .min_w(px(0.0))
                .gap(px(4.0))
                .child(
                    body(name)
                        .text_size(move || px(text_size(props.size.get())))
                        .text_color(move || theme().foreground)
                        .truncate(),
                )
                .child(
                    text(move || SharedString::from(detail()))
                        .font_family(FONT_MONO.family)
                        .text_size(TEXT_LABEL)
                        .text_color(move || {
                            if failed() {
                                theme().foreground
                            } else {
                                theme().muted_foreground
                            }
                        }),
                )
                .child(when(uploading, move || {
                    progress_bar()
                        .value(move || file.with(|f| f.progress))
                        .label(name)
                        .size(Size::Small)
                })),
        )
        .child(secondary(
            view()
                .flex_row()
                .gap(px(4.0))
                .child(when(failed, move || {
                    button()
                        .label(SharedString::from(copy::FILE_RETRY))
                        .variant(ButtonVariant::Ghost)
                        .size(Size::Small)
                        .disabled(props.disabled)
                        .on_press(move || cx.emit(FileCardEvent::Retry))
                }))
                .child(remove()),
            out,
        ));
    region(touch_target(face))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(progress: Option<f64>, error: &str) -> FileItem {
        FileItem {
            name: "kick.wav".into(),
            size: Some(2048.0),
            progress,
            error: error.to_string().into(),
        }
    }

    #[test]
    fn the_extension_marks_the_file_in_capitals() {
        assert_eq!(extension("Night drive.wav"), "WAV");
        assert_eq!(extension("README"), "");
    }

    #[test]
    fn the_spoken_name_carries_size_and_state() {
        let idle = spoken(&item(None, ""));
        assert!(idle.contains("kick.wav") && idle.contains("2.0 KB"));
        assert!(spoken(&item(Some(0.5), "")).contains("50 percent"));
        assert!(spoken(&item(Some(1.0), "")).contains(copy::FILE_DONE));
        assert!(spoken(&item(Some(0.5), "Too large")).contains("Too large"));
    }
}
