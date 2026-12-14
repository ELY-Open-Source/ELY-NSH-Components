//! 1260 ReplacePreview: replace across a file before doing it: find and replace fields, the file before and after the replace as a diff, and a key to replace all. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, DiffViewerVariant, Size, StackVariant, button, diff_viewer, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReplacePreview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReplacePreviewProps {
    /// The file's lines.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The first text to find.
    #[prop(default)]
    pub find: Prop<SharedString>,
    /// The first replacement.
    #[prop(default)]
    pub replace: Prop<SharedString>,
    /// Split or unified diff.
    #[prop(default)]
    pub variant: Prop<ReplacePreviewVariant>,
}

/// The looks of [`ReplacePreview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReplacePreviewVariant {
    /// Side by side.
    #[default]
    Split,
    /// Unified.
    Unified,
}

/// What a [`ReplacePreview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReplacePreviewEvent {
    /// Replace all was pressed.
    #[args(find, replace)]
    Apply(String, String),
}

/// replace across a file before doing it: find and replace fields, the file before and after the replace as a diff, and a key to replace all.
#[component]
pub fn ReplacePreview(props: ReplacePreviewProps, cx: Scope<ReplacePreviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let find = signal(props.find.get_untracked().to_string());
            effect(move || find.set(props.find.get().to_string()));
            let put = signal(props.replace.get_untracked().to_string());
            effect(move || put.set(props.replace.get().to_string()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let hit = move || props.lines.with(|l| find.with(|f| (0..l.len()).filter(|i| !f.is_empty() && l[*i].contains(f.as_str())).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::RP_FIND()).value(props.find).placeholder(copy::RP_FIND_HINT()).size(Size::Small).on_change(move |v: &String| find.set(v.clone()))
                        )
                        .child(
                            text_field().label(copy::RP_REPLACE()).value(props.replace).placeholder(copy::RP_REPLACE_HINT()).size(Size::Small).on_change(move |v: &String| put.set(v.clone()))
                        )
                )
                .child(
                    diff_viewer().label(copy::RP_LABEL()).titles(split(copy::RP_SIDES())).counts(split(copy::RP_COUNTS())).modes(split(copy::RP_MODES()))
                        .before(Prop::bind(move || props.lines.with(|l| hit().into_iter().map(|i| l[i].clone()).collect::<Vec<_>>())))
                        .after(Prop::bind(move || props.lines.with(|l| hit().into_iter().map(|i| SharedString::from(find.with(|f| put.with(|p| l[i].replace(f.as_str(), p))))).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ReplacePreviewVariant::Split => DiffViewerVariant::Split, ReplacePreviewVariant::Unified => DiffViewerVariant::Unified }))
                )
                .child(
                    button().label(Prop::bind(move || SharedString::from(copy::RP_ALL().replace("{n}", &hit().len().to_string())))).variant(ButtonVariant::Primary).size(Size::Small)
                        .on_press(move || cx.emit(ReplacePreviewEvent::Apply(find.get(), put.get())))
                )
        })
    })
}
