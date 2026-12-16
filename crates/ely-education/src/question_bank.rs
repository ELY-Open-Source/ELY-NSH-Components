//! 0992 QuestionBank: a teacher's stock of questions: a search, chips for question type, the questions with their type and difficulty to tick, and a key that adds the ticked ones to a test. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, ChipSelectVariant, Size, StackVariant, button, checkbox_group, chip_select, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuestionBank`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestionBankProps {
    /// The questions.
    #[prop(default)]
    pub questions: Prop<Vec<SharedString>>,
    /// Each question's type.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each question's difficulty.
    #[prop(default)]
    pub levels: Prop<Vec<SharedString>>,
    /// List or cards.
    #[prop(default)]
    pub variant: Prop<QuestionBankVariant>,
}

/// The looks of [`QuestionBank`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuestionBankVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`QuestionBank`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionBankEvent {
    /// The ticked questions were added, by index in the full list.
    #[args(questions)]
    Add(Vec<u32>),
}

/// a teacher's stock of questions: a search, chips for question type, the questions with their type and difficulty to tick, and a key that adds the ticked ones to a test.
#[component]
pub fn QuestionBank(props: QuestionBankProps, cx: Scope<QuestionBankEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let types = signal(Vec::<String>::new());
            let ticked = signal(Vec::<String>::new());
            let kinds = move || { let mut k: Vec<SharedString> = Vec::new(); for x in props.kinds.get() { if !k.contains(&x) { k.push(x) } } k };
            let keep = move || props.questions.with(|q| props.kinds.with(|k| { let s = query.with(|s| s.trim().to_lowercase());
                (0..q.len()).filter(|i| (s.is_empty() || q[*i].to_lowercase().contains(&s)) && types.with(|t| t.is_empty() || k.get(*i).is_some_and(|x| t.iter().any(|y| y.as_str() == x.as_ref())))).collect::<Vec<_>>() }));
            let chosen = move || props.questions.with(|q| ticked.with(|t| (0..q.len() as u32).filter(|i| t.iter().any(|s| s.as_str() == q[*i as usize].as_ref())).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::QK_SEARCH()).placeholder(copy::QK_PLACEHOLDER()).clear(copy::QK_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    chip_select().label(copy::QK_TYPES()).items(Prop::bind(kinds)).variant(ChipSelectVariant::Outline).size(Size::Small).on_change(move |v: &Vec<String>| types.set(v.clone()))
                )
                .child(
                    checkbox_group().label(copy::QK_LABEL())
                        .items(Prop::bind(move || { let k = keep(); props.questions.with(|q| k.iter().map(|i| q[*i].clone()).collect::<Vec<_>>()) }))
                        .hints(Prop::bind(move || { let k = keep(); props.kinds.with(|t| props.levels.with(|l| k.iter().map(|i| SharedString::from(copy::QK_HINT().replace("{kind}", t.get(*i).map(|x| x.as_ref()).unwrap_or("")).replace("{level}", l.get(*i).map(|x| x.as_ref()).unwrap_or("")))).collect::<Vec<_>>())) }))
                        .value(Prop::bind(move || ticked.with(|t| t.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { QuestionBankVariant::List => CheckboxGroupVariant::List, QuestionBankVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| ticked.set(v.clone()))
                )
                .child(
                    button().label(Prop::bind(move || SharedString::from(copy::QK_ADD().replace("{n}", &ticked.with(|t| t.len()).to_string())))).variant(ButtonVariant::Primary).disabled(Prop::bind(move || ticked.with(|t| t.is_empty())))
                        .on_press(move || cx.emit(QuestionBankEvent::Add(chosen())))
                )
        })
    })
}
