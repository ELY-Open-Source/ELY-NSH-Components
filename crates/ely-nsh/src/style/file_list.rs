//! FileList: FileCards in a virtualized column, under an upload total, or as a sideways bar of chips.

use nsh_core::prelude::*;

use super::{
    file_card::{FileCardVariant, FileItem, FileRow, file_card},
    progress::progress_bar,
    roving::Roving,
    tokens::{SPACE_SMALL, Size},
    typography::{label, value},
};
use crate::{alias, copy, headless::keys::bind_while};

/// The look of a [`FileList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FileListVariant {
    /// A column of file rows; only the rows in view exist.
    #[default]
    Default,
    /// The rows under the count done and an overall bar.
    Progress,
    /// A sideways row of file chips, for a message's attachments.
    Bar,
}

/// The props of [`FileList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileListProps {
    /// What the list is, uppercased above it; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The files.
    #[prop(default)]
    pub files: Prop<Vec<FileItem>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FileListVariant>,
    /// Small, default or large rows.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No actions; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`FileList`]; each carries the file's place in `files`.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileListEvent {
    /// A file was pressed.
    Press(u32),
    /// A file's Remove was pressed.
    Remove(u32),
    /// A failed file's Retry was pressed.
    Retry(u32),
}

/// Files done of all, and the mean progress over all of them (a file not started counts 0); none when nothing uploads.
pub fn total(files: &[FileItem]) -> Option<(usize, usize, f64)> {
    if files.iter().all(|f| f.progress.is_none()) {
        return None;
    }
    let done = files
        .iter()
        .filter(|f| f.progress.is_some_and(|p| p >= 1.0))
        .count();
    let sum: f64 = files
        .iter()
        .map(|f| f.progress.unwrap_or(0.0).clamp(0.0, 1.0))
        .sum();
    Some((done, files.len(), sum / files.len() as f64))
}

/// A key on the active file besides moving and pressing.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Act {
    Remove,
    Retry,
}

const ACTS: &[(&str, Act)] = &[
    ("delete", Act::Remove),
    ("backspace", Act::Remove),
    ("r", Act::Retry),
];

fn row_height(size: Size) -> f32 {
    match size {
        Size::Small => 56.0,
        Size::Default => 64.0,
        Size::Large => 72.0,
    }
}

/// Files as FileCards; the column virtualizes, the bar scrolls sideways.
#[component]
pub fn FileList(props: FileListProps, cx: Scope<FileListEvent>) -> impl IntoElement {
    let files = props.files;
    let name = move || {
        let given = props.label.get();
        let bar = props.variant.get() == FileListVariant::Bar;
        if given.is_empty() && bar {
            SharedString::from(copy::ATTACH_LABEL)
        } else {
            given
        }
    };
    let variant = props.variant.get_untracked();
    let bar = variant == FileListVariant::Bar;
    let count = move || files.with(Vec::len) as u32;
    let press = move |i: u32| {
        if !props.disabled.get_untracked() {
            cx.emit(FileListEvent::Press(i))
        }
    };
    let any = move || 0..count();
    let keys = if bar {
        Roving::across(count, any, press)
    } else {
        Roving::new(count, any, press)
    };
    bind_while(
        move || keys.holds() && !props.disabled.get(),
        ACTS,
        move |act| {
            let Some(i) = keys.current(untracked(count)) else {
                return;
            };
            let failed =
                files.with_untracked(|f| f.get(i as usize).is_some_and(|f| !f.error.is_empty()));
            match act {
                Act::Remove => cx.emit(FileListEvent::Remove(i)),
                Act::Retry if failed => cx.emit(FileListEvent::Retry(i)),
                Act::Retry => {}
            }
        },
    );
    let card = move |at: Position, look: FileCardVariant| {
        let i = move || at.index() as u32;
        file_card()
            .file(move || files.with(|f| f.get(at.index()).cloned().unwrap_or_default()))
            .variant(look)
            .size(props.size)
            .disabled(props.disabled)
            .row(move || {
                if keys.on(i()) {
                    FileRow::Active
                } else if keys.near(i()) {
                    FileRow::Near
                } else {
                    FileRow::Idle
                }
            })
            .on_press(move || {
                keys.active.set(i());
                cx.emit(FileListEvent::Press(i()))
            })
            .on_remove(move || cx.emit(FileListEvent::Remove(i())))
            .on_retry(move || cx.emit(FileListEvent::Retry(i())))
    };
    let head = view().flex_col().gap(SPACE_SMALL).child(label(name));
    let look = if bar {
        FileCardVariant::Compact
    } else {
        FileCardVariant::Default
    };
    let list = virtual_list(move || count() as usize, move |at: Position| card(at, look))
        .element_ref(&keys.list)
        .focusable(move || count() > 0 && !props.disabled.get())
        .label(name)
        .on_focus(move || keys.focus(true))
        .on_blur(move || keys.focus(false))
        .on_viewable_items_change(move |v: &ViewableItems| keys.viewable(v));
    if bar {
        return view()
            .flex_col()
            .gap(SPACE_SMALL)
            .role(AccessibilityRole::Group)
            .label(name)
            .child(head)
            .child(
                list.horizontal()
                    .w_full()
                    .h(px(48.0))
                    .column_gap(px(8.0))
                    .estimated_item_size(px(200.0)),
            );
    }
    let summary = move || files.with(|f| total(f));
    let header = (variant == FileListVariant::Progress).then(|| {
        view().child(when(
            move || summary().is_some(),
            move || {
                view()
                    .flex_col()
                    .gap(px(8.0))
                    .child(value(move || {
                        let (done, all, _) = summary().unwrap_or_default();
                        SharedString::from(
                            copy::FILE_TOTAL
                                .replace("{done}", &done.to_string())
                                .replace("{n}", &all.to_string()),
                        )
                    }))
                    .child(
                        progress_bar()
                            .label(name)
                            .value(move || summary().map(|(_, _, mean)| mean)),
                    )
            },
        ))
    });
    let rows = list
        .flex_1()
        .min_h(px(0.0))
        .estimated_item_size(px(row_height(props.size.get_untracked())));
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(name)
        .child(head)
        .children(header)
        .child(rows)
}

alias!(
    FileList,
    FileListVariant::Progress,
    #[doc = "Uploads as rows with their bars, under the count done and an overall bar."]
    UploadProgress
);
alias!(
    FileList,
    FileListVariant::Bar,
    #[doc = "A message's attachments as a sideways row of chips."]
    AttachmentBar
);

#[cfg(test)]
mod tests {
    use super::*;

    fn at(progress: Option<f64>) -> FileItem {
        FileItem {
            progress,
            ..FileItem::default()
        }
    }

    #[test]
    fn the_total_counts_done_files_and_averages_the_tracked_ones() {
        assert_eq!(total(&[at(None)]), None);
        let (done, all, mean) = total(&[at(Some(1.0)), at(Some(0.5)), at(None)]).unwrap();
        assert_eq!((done, all), (1, 3));
        assert!((mean - 0.5).abs() < 1e-9);
        let (_, _, half) = total(&[at(Some(1.0)), at(None)]).unwrap();
        assert!((half - 0.5).abs() < 1e-9);
    }
}
