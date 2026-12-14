//! 0986 MistakeBook: the questions a learner got wrong, kept to revisit: subject chips that filter them, the list, and for the one chosen its right answer with keys to try it again or mark it learned. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, DescriptionListVariant, ListVariant, Size, StackVariant, button, chip_select, description_list, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MistakeBook`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MistakeBookProps {
    /// The questions got wrong.
    #[prop(default)]
    pub questions: Prop<Vec<SharedString>>,
    /// Each question's subject.
    #[prop(default)]
    pub subjects: Prop<Vec<SharedString>>,
    /// Each question's right answer.
    #[prop(default)]
    pub answers: Prop<Vec<SharedString>>,
    /// Rows or numbered.
    #[prop(default)]
    pub variant: Prop<MistakeBookVariant>,
}

/// The looks of [`MistakeBook`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MistakeBookVariant {
    /// Rows.
    #[default]
    Rows,
    /// Numbered.
    Index,
}

/// What a [`MistakeBook`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MistakeBookEvent {
    /// Trying again was asked for, by index in the full list.
    #[args(question)]
    Retry(u32),
    /// A question was marked learned.
    #[args(question)]
    Learned(u32),
}

/// the questions a learner got wrong, kept to revisit: subject chips that filter them, the list, and for the one chosen its right answer with keys to try it again or mark it learned.
#[component]
pub fn MistakeBook(props: MistakeBookProps, cx: Scope<MistakeBookEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<String>::new());
            let at = signal(None::<u32>);
            let subjects = move || { let mut s: Vec<SharedString> = Vec::new(); for x in props.subjects.get() { if !s.contains(&x) { s.push(x) } } s };
            let shown = move || props.subjects.with(|s| props.questions.with(|q| (0..q.len() as u32).filter(|i| picked.with(|p| p.is_empty() || s.get(*i as usize).is_some_and(|x| p.iter().any(|y| y.as_str() == x.as_ref())))).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::MB_SUBJECTS()).items(Prop::bind(subjects)).variant(ChipSelectVariant::Accent).size(Size::Small).on_change(move |v: &Vec<String>| { picked.set(v.clone()); at.set(None) })
                )
                .child(
                    list().label(copy::MB_LABEL()).empty(copy::MB_EMPTY())
                        .items(Prop::bind(move || { let k = shown(); props.questions.with(|q| k.iter().map(|i| q[*i as usize].clone()).collect::<Vec<_>>()) }))
                        .descriptions(Prop::bind(move || { let k = shown(); props.subjects.with(|s| k.iter().filter_map(|i| s.get(*i as usize).cloned()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { MistakeBookVariant::Rows => ListVariant::Rows, MistakeBookVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| at.set(shown().get(*i as usize).copied()))
                )
                .child(
                    description_list().title(copy::MB_ANSWER()).terms(vec![SharedString::from(copy::MB_RIGHT())]).details(Prop::bind(move || at.get().and_then(|i| props.answers.with(|a| a.get(i as usize).cloned())).into_iter().collect::<Vec<_>>())).variant(DescriptionListVariant::Rows)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::MB_RETRY()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || at.get().is_none())).on_press(move || { if let Some(i) = at.get() { cx.emit(MistakeBookEvent::Retry(i)) } })
                        )
                        .child(
                            button().label(copy::MB_LEARNED()).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || at.get().is_none())).on_press(move || { if let Some(i) = at.get() { cx.emit(MistakeBookEvent::Learned(i)) } })
                        )
                )
        })
    })
}
