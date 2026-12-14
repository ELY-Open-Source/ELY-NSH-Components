//! 0981 AnswerReview: going back over a marked test: each question with the learner's answer, the right one and the mark in a table; the row chosen shows why the answer is right. (compose 0ca0a536)

use ely_nsh_base::{CalloutVariant, DataTableVariant, StackVariant, callout, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AnswerReview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AnswerReviewProps {
    /// Each question: number, your answer, right answer, mark.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Why each right answer is right.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// Outline, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<AnswerReviewVariant>,
}

/// The looks of [`AnswerReview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AnswerReviewVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`AnswerReview`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AnswerReviewEvent {
    /// A question was chosen.
    #[args(question)]
    Select(u32),
}

/// going back over a marked test: each question with the learner's answer, the right one and the mark in a table; the row chosen shows why the answer is right.
#[component]
pub fn AnswerReview(props: AnswerReviewProps, cx: Scope<AnswerReviewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(None::<u32>);
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::AW_LABEL()).columns(split(copy::AW_COLUMNS())).rows(props.rows).empty(copy::AW_EMPTY()).sort(copy::AW_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { AnswerReviewVariant::Outline => DataTableVariant::Outline, AnswerReviewVariant::Striped => DataTableVariant::Striped, AnswerReviewVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { at.set(Some(*i)); cx.emit(AnswerReviewEvent::Select(*i)) })
                )
                .child(
                    callout().title(Prop::bind(move || match at.get() { Some(i) => SharedString::from(copy::AW_WHY().replace("{n}", &(i + 1).to_string())), None => SharedString::from(copy::AW_PICK()) }))
                        .body(Prop::bind(move || at.get().and_then(|i| props.reasons.with(|r| r.get(i as usize).cloned())).unwrap_or_default())).variant(CalloutVariant::Note)
                )
        })
    })
}
