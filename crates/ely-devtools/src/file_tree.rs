//! 1160 FileTree: a repository's files as an outline with a size column, and a find field that narrows it to the names that match. (compose 849b3d11)

use ely_nsh_base::{Size, StackVariant, TextVariant, TreeTableVariant, search_field, stack, text, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FileTree`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FileTreeProps {
    /// Each folder or file, in outline order.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each entry's depth, 0 at the top.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Each entry's size; empty for folders.
    #[prop(default)]
    pub sizes: Prop<Vec<SharedString>>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<FileTreeVariant>,
}

/// The looks of [`FileTree`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FileTreeVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`FileTree`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileTreeEvent {
    /// An entry was opened: its index.
    #[args(entry)]
    Open(u32),
}

/// a repository's files as an outline with a size column, and a find field that narrows it to the names that match.
#[component]
pub fn FileTree(props: FileTreeProps, cx: Scope<FileTreeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.names.with(|n| n.iter().enumerate().filter(|(_, x)| query.with(|q| q.is_empty() || x.to_lowercase().contains(&q.to_lowercase()))).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::FT_FIND()).placeholder(copy::FT_FIND_HINT()).clear(copy::FT_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                )
                .child(
                    tree_table().label(copy::FT_LABEL()).columns(split(copy::FT_COLUMNS()))
                        .rows(Prop::bind(move || props.names.with(|n| props.sizes.with(|s| keep().into_iter().map(|i| vec![n[i].clone(), s.get(i).cloned().unwrap_or_default()]).collect::<Vec<_>>()))))
                        .depths(Prop::bind(move || if query.with(|q| q.is_empty()) { props.depths.get() } else { keep().into_iter().map(|_| 0).collect() }))
                        .variant(Prop::bind(move || match props.variant.get() { FileTreeVariant::Table => TreeTableVariant::Table, FileTreeVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(FileTreeEvent::Open(*at as u32)) } })
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::FT_COUNT().replace("{n}", &keep().len().to_string()))))
                )
        })
    })
}
