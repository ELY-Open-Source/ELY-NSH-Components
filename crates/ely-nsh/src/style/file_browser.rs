//! FileBrowser: the path as a Breadcrumb over a virtualized column of folders and files; a folder opens, a file is chosen.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    breadcrumb::breadcrumb,
    glyph::{Glyph, paint},
    resolve,
    roving::Roving,
    tokens::{FONT_MONO, SPACE_SMALL, Size, TEXT_LABEL, focus_ring},
    typography::{body, label},
};
use crate::{
    copy,
    headless::{files::size_text, motion::QUICK_MS},
};

/// One entry of a [`FileBrowser`] folder.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct FileEntry {
    /// Its name.
    pub name: SharedString,
    /// A folder, which opens, rather than a file.
    pub folder: bool,
    /// A file's size in bytes; none hides it.
    pub size: Option<f64>,
}

/// The props of [`FileBrowser`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileBrowserProps {
    /// What screen readers call the browser.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The folders from the root to the one shown.
    #[prop(default)]
    pub path: Prop<Vec<SharedString>>,
    /// What the shown folder holds; the app owns it.
    #[prop(default)]
    pub entries: Prop<Vec<FileEntry>>,
    /// The chosen entry's place in `entries`.
    #[prop(default)]
    pub selected: Prop<Option<u32>>,
    /// Small, default or large rows.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`FileBrowser`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileBrowserEvent {
    /// An entry was pressed: its place in `entries`; a folder asks to open.
    Open(u32),
    /// A folder of the path was pressed: its place in `path`.
    Navigate(u32),
}

/// What screen readers say for `entry`.
pub fn spoken(entry: &FileEntry) -> String {
    if entry.folder {
        copy::FILE_FOLDER.replace("{name}", &entry.name)
    } else {
        let size = entry.size.and_then(size_text).unwrap_or_default();
        copy::FILE_ITEM
            .replace("{name}", &entry.name)
            .replace("{size}", &size)
    }
}

fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (32.0, 12.0),
        Size::Default => (40.0, 14.0),
        Size::Large => (48.0, 16.0),
    }
}

/// Entries are rows in NSH's virtual list; the app reads the folder and serves `entries`.
#[component]
pub fn FileBrowser(props: FileBrowserProps, cx: Scope<FileBrowserEvent>) -> impl IntoElement {
    let entries = props.entries;
    let metric = move || metrics(props.size.get());
    let keys = Roving::new(
        move || entries.with(Vec::len) as u32,
        move || 0..entries.with(Vec::len) as u32,
        move |i| cx.emit(FileBrowserEvent::Open(i)),
    );
    let row = move |at: Position| {
        let entry = move || entries.with(|e| e.get(at.index()).cloned().unwrap_or_default());
        let chosen = move || props.selected.get() == Some(at.index() as u32);
        let face = view()
            .flex_row()
            .items_center()
            .gap(px(16.0))
            .h(move || px(metric().0))
            .px(px(12.0))
            .relative()
            .role(AccessibilityRole::Button)
            .focusable(false)
            .label(move || SharedString::from(spoken(&entry())))
            .accessibility_state(move || AccessibilityState {
                selected: chosen(),
                ..AccessibilityState::default()
            })
            .on_press(move || {
                keys.active.set(at.index() as u32);
                cx.emit(FileBrowserEvent::Open(at.index() as u32))
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .style_when(move || keys.on(at.index() as u32), focus_ring)
            .child(when(chosen, || {
                view()
                    .absolute()
                    .left(px(0.0))
                    .top(px(8.0))
                    .bottom(px(8.0))
                    .w(px(2.0))
                    .bg(move || theme().primary)
            }))
            .child(
                body(move || entry().name)
                    .flex_1()
                    .text_size(move || px(metric().1))
                    .text_color(move || theme().foreground)
                    .truncate(),
            )
            .child(when(
                move || !entry().folder,
                move || {
                    text(move || {
                        SharedString::from(entry().size.and_then(size_text).unwrap_or_default())
                    })
                    .font_family(FONT_MONO.family)
                    .text_size(TEXT_LABEL)
                    .text_color(move || theme().muted_foreground)
                },
            ))
            .child(when(
                move || entry().folder,
                || {
                    canvas(|| paint(Glyph::ChevronRight, 16.0, resolve(theme().muted_foreground)))
                        .w(px(16.0))
                        .h(px(16.0))
                },
            ));
        touch_target(face)
    };
    let rows = virtual_list(move || entries.with(Vec::len), row)
        .element_ref(&keys.list)
        .focusable(move || entries.with(|e| !e.is_empty()))
        .label(SharedString::from(copy::BROWSER_LABEL))
        .on_focus(move || keys.focus(true))
        .on_blur(move || keys.focus(false))
        .on_viewable_items_change(move |v: &ViewableItems| keys.viewable(v))
        .flex_1()
        .min_h(px(0.0))
        .estimated_item_size(px(metric().0));
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(move || {
            let given = props.label.get();
            if given.is_empty() {
                SharedString::from(copy::BROWSER_LABEL)
            } else {
                given
            }
        })
        .child(
            breadcrumb()
                .items(props.path)
                .size(props.size)
                .on_select(move |i: &u32| cx.emit(FileBrowserEvent::Navigate(*i))),
        )
        .child(when(
            move || entries.with(Vec::is_empty),
            || label(SharedString::from(copy::FILE_EMPTY)),
        ))
        .child(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_and_files_say_what_they_are() {
        let folder = FileEntry {
            name: "Stems".into(),
            folder: true,
            size: None,
        };
        let file = FileEntry {
            name: "kick.wav".into(),
            folder: false,
            size: Some(1024.0),
        };
        assert!(spoken(&folder).contains("Stems"));
        assert!(spoken(&file).contains("1.0 KB"));
    }
}
