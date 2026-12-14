//! 2123 Codex: the codex: a search, the categories to filter by, the entries found with the undiscovered ones hidden, and the chosen entry's picture and text. (compose d6285785)

use ely_nsh_base::{CardVariant, ImageVariant, ListVariant, SearchFieldVariant, Size, StackVariant, card, chip_select, image, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Codex`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CodexProps {
    /// The entries.
    #[prop(default)]
    pub entries: Prop<Vec<SharedString>>,
    /// Each entry's category.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// Each entry's text.
    #[prop(default)]
    pub texts: Prop<Vec<SharedString>>,
    /// The entries discovered.
    #[prop(default)]
    pub found: Prop<Vec<u32>>,
    /// The chosen entry's picture.
    #[prop(default)]
    pub picture: Prop<SharedString>,
    /// Outline or quiet search.
    #[prop(default)]
    pub variant: Prop<CodexVariant>,
}

/// The looks of [`Codex`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CodexVariant {
    /// Outline search.
    #[default]
    Outline,
    /// Quiet search.
    Quiet,
}

/// What a [`Codex`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodexEvent {
    /// An entry was opened.
    #[args(entry)]
    Open(u32),
}

/// the codex: a search, the categories to filter by, the entries found with the undiscovered ones hidden, and the chosen entry's picture and text.
#[component]
pub fn Codex(props: CodexProps, cx: Scope<CodexEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let kinds = signal(Vec::<String>::new());
            let chosen = signal(u32::MAX);
            let shown = move || props.entries.with(|e| e.iter().enumerate().filter(|(i, n)| {
              let k = props.kinds.with(|k| k.get(*i).copied().unwrap_or(0)) as usize;
              (kinds.with(|f| f.is_empty()) || kinds.with(|f| ely_nsh_base::copy::parts(copy::CX_KINDS()).into_iter().nth(k).is_some_and(|a| f.iter().any(|x| x.as_str() == a.as_str()))))
                && (query.with(|q| q.is_empty()) || n.to_lowercase().contains(&query.get().to_lowercase()))
            }).map(|(i, _)| i as u32).collect::<Vec<_>>());
            let name = move |i: u32| if props.found.with(|f| f.contains(&i)) { props.entries.with(|e| e.get(i as usize).cloned().unwrap_or_default()) } else { SharedString::from(copy::CX_UNKNOWN()) };
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::CX_SEARCH()).placeholder(copy::CX_HINT()).clear(copy::CX_CLEAR()).on_change(move |v: &String| query.set(v.clone()))
                        .variant(Prop::bind(move || match props.variant.get() { CodexVariant::Outline => SearchFieldVariant::Outline, CodexVariant::Quiet => SearchFieldVariant::Quiet }))
                )
                .child(
                    chip_select().label(copy::CX_FILTER()).items(split(copy::CX_KINDS())).size(Size::Small).on_change(move |v: &Vec<String>| kinds.set(v.clone()))
                )
                .child(
                    list().label(copy::CX_TITLE()).empty(copy::CX_EMPTY()).variant(ListVariant::Rows).items(Prop::bind(move || shown().into_iter().map(name).collect::<Vec<_>>()))
                        .on_select(move |k: &u32| { let i = shown().get(*k as usize).copied().unwrap_or(u32::MAX); if props.found.with(|f| f.contains(&i)) { chosen.set(i); cx.emit(CodexEvent::Open(i)) } })
                )
                .child(
                    card().title(Prop::bind(move || if chosen.get() == u32::MAX { SharedString::default() } else { name(chosen.get()) })).variant(CardVariant::Rail)
                        .body(Prop::bind(move || props.texts.with(|t| t.get(chosen.get() as usize).cloned().unwrap_or_default())))
                        .child(
                            image().src(props.picture).alt(copy::CX_PICTURE()).fallback(copy::CX_NO_PICTURE()).ratio(1.6).variant(ImageVariant::Plate)
                        )
                )
        })
    })
}
