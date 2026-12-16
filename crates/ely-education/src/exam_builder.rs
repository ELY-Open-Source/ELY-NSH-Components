//! 0993 ExamBuilder: putting a test together: the bank on the left and the test on the right with keys to move questions across, the test's question count, points and minutes, and a key that publishes it. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, HeadingVariant, KpiStripVariant, Size, StackVariant, TransferListWords, button, heading, kpi_strip, stack, transfer_list};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExamBuilder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExamBuilderProps {
    /// The test.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Every question in the bank.
    #[prop(default)]
    pub questions: Prop<Vec<SharedString>>,
    /// Each question's points.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// The questions already in the test.
    #[prop(default)]
    pub chosen: Prop<Vec<SharedString>>,
    /// Strip or ink totals.
    #[prop(default)]
    pub variant: Prop<ExamBuilderVariant>,
}

/// The looks of [`ExamBuilder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExamBuilderVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// What a [`ExamBuilder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExamBuilderEvent {
    /// The test's questions changed.
    #[args(questions)]
    Change(Vec<String>),
    /// Publishing was asked for.
    Publish,
}

/// putting a test together: the bank on the left and the test on the right with keys to move questions across, the test's question count, points and minutes, and a key that publishes it.
#[component]
pub fn ExamBuilder(props: ExamBuilderProps, cx: Scope<ExamBuilderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mut words = TransferListWords::default();
            (words.source, words.target, words.add, words.remove) = (copy::EB_BANK().into(), copy::EB_TEST().into(), copy::EB_ADD().into(), copy::EB_REMOVE().into());
            (words.add_all, words.remove_all, words.search, words.count, words.empty) = (copy::EB_ADD_ALL().into(), copy::EB_REMOVE_ALL().into(), copy::EB_SEARCH().into(), copy::EB_COUNT().into(), copy::EB_EMPTY().into());
            let picked = signal(Vec::<String>::new());
            effect(move || picked.set(props.chosen.with(|c| c.iter().map(|x| x.to_string()).collect())));
            let totals = move || { let (n, p) = props.questions.with(|q| props.points.with(|pt| picked.with(|k| q.iter().zip(pt).filter(|(x, _)| k.iter().any(|s| s.as_str() == x.as_ref())).fold((0u32, 0.0f64), |(n, s), (_, p)| (n + 1, s + p)))));
                vec![n.to_string().into(), format!("{p:.0}").into(), format!("{:.0}", p * 1.5).into()] };
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).variant(HeadingVariant::Section)
                )
                .child(
                    transfer_list().items(props.questions).value(props.chosen).size(Size::Small)
                        .words(words)
                        .on_change(move |v: &Vec<String>| { picked.set(v.clone()); cx.emit(ExamBuilderEvent::Change(v.clone())) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            kpi_strip().label(copy::EB_TOTALS()).items(split(copy::EB_ITEMS())).values(Prop::bind(totals))
                                .variant(Prop::bind(move || match props.variant.get() { ExamBuilderVariant::Strip => KpiStripVariant::Strip, ExamBuilderVariant::Ink => KpiStripVariant::Ink }))
                        )
                        .child(
                            button().label(copy::EB_PUBLISH()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || picked.with(|p| p.is_empty()))).on_press(move || cx.emit(ExamBuilderEvent::Publish))
                        )
                )
        })
    })
}
