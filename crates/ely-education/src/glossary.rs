//! 0947 Glossary: a course's terms A to Z: a search and letter chips that narrow them, the terms filed under their first letter with sticky letter bands, and the term chosen with its meaning. (compose 06b0671c)

use ely_nsh_base::{CalloutVariant, ChipSelectVariant, Size, StackVariant, StickyHeaderVariant, callout, chip_select, search_field, stack, sticky_header};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Glossary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GlossaryProps {
    /// The terms.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Each term's meaning.
    #[prop(default)]
    pub meanings: Prop<Vec<SharedString>>,
    /// Band or rule headers.
    #[prop(default)]
    pub variant: Prop<GlossaryVariant>,
}

/// The looks of [`Glossary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GlossaryVariant {
    /// Bands.
    #[default]
    Band,
    /// Rules.
    Rule,
}

/// What a [`Glossary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GlossaryEvent {
    /// A term was chosen, by index in the full list.
    #[args(term)]
    Select(u32),
}

/// a course's terms A to Z: a search and letter chips that narrow them, the terms filed under their first letter with sticky letter bands, and the term chosen with its meaning.
#[component]
pub fn Glossary(props: GlossaryProps, cx: Scope<GlossaryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let letters = signal(Vec::<String>::new());
            let at = signal(None::<usize>);
            let letter = |s: &str| s.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
            let order = move || props.terms.with(|t| props.meanings.with(|m| {
                let q = query.with(|q| q.trim().to_lowercase());
                let mut keep: Vec<usize> = (0..t.len()).filter(|i| (q.is_empty() || t[*i].to_lowercase().contains(&q) || m.get(*i).is_some_and(|x| x.to_lowercase().contains(&q)))
                    && letters.with(|l| l.is_empty() || l.contains(&letter(&t[*i])))).collect();
                keep.sort_by_key(|i| t[*i].to_lowercase());
                keep
            }));
            let all = move || props.terms.with(|t| { let mut l: Vec<String> = t.iter().map(|x| letter(x)).collect(); l.sort(); l.dedup(); l.into_iter().map(SharedString::from).collect::<Vec<_>>() });
            let groups = move || props.terms.with(|t| { let mut g: Vec<(String, u32)> = Vec::new(); for i in order() { let l = letter(&t[i]); match g.last_mut() { Some(last) if last.0 == l => last.1 += 1, _ => g.push((l, 1)) } } g });
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::GL_SEARCH()).placeholder(copy::GL_PLACEHOLDER()).clear(copy::GL_CLEAR()).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    chip_select().label(copy::GL_LETTERS()).items(Prop::bind(all)).variant(ChipSelectVariant::Outline).size(Size::Small).on_change(move |v: &Vec<String>| letters.set(v.clone()))
                )
                .child(
                    sticky_header().label(copy::GL_LABEL())
                        .sections(Prop::bind(move || groups().into_iter().map(|(l, _)| SharedString::from(l)).collect::<Vec<_>>()))
                        .counts(Prop::bind(move || groups().into_iter().map(|(_, n)| n).collect::<Vec<_>>()))
                        .rows(Prop::bind(move || props.terms.with(|t| order().into_iter().map(|i| t[i].clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { GlossaryVariant::Band => StickyHeaderVariant::Band, GlossaryVariant::Rule => StickyHeaderVariant::Rule }))
                        .on_select(move |i: &u32| { if let Some(x) = order().get(*i as usize) { at.set(Some(*x)); cx.emit(GlossaryEvent::Select(*x as u32)) } })
                )
                .child(
                    callout().title(Prop::bind(move || at.get().and_then(|i| props.terms.with(|t| t.get(i).cloned())).unwrap_or_else(|| SharedString::from(copy::GL_PICK()))))
                        .body(Prop::bind(move || at.get().and_then(|i| props.meanings.with(|m| m.get(i).cloned())).unwrap_or_default())).variant(CalloutVariant::Note)
                )
        })
    })
}
