//! 1972 FactCheckBox: a fact check: the claim and who made it, the verdict on a five-step scale, and the sources behind it. (compose 91068e5b)

use ely_nsh_base::{BlockquoteVariant, CardVariant, ListVariant, RatingVariant, Size, StackVariant, blockquote, card, list, rating, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FactCheckBox`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FactCheckBoxProps {
    /// What was said.
    #[prop(default)]
    pub claim: Prop<SharedString>,
    /// Who said it.
    #[prop(default)]
    pub claimant: Prop<SharedString>,
    /// The verdict, 1 false to 5 true.
    #[prop(default)]
    pub verdict: Prop<u32>,
    /// The sources.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Pads or bars.
    #[prop(default)]
    pub variant: Prop<FactCheckBoxVariant>,
}

/// The looks of [`FactCheckBox`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FactCheckBoxVariant {
    /// Pads.
    #[default]
    Pads,
    /// Bars.
    Bars,
}

/// What a [`FactCheckBox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FactCheckBoxEvent {
    /// A source was opened.
    #[args(source)]
    Source(u32),
}

/// a fact check: the claim and who made it, the verdict on a five-step scale, and the sources behind it.
#[component]
pub fn FactCheckBox(props: FactCheckBoxProps, cx: Scope<FactCheckBoxEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let word = move || split(copy::FC_VERDICTS()).get((props.verdict.get().clamp(1, 5) - 1) as usize).cloned().unwrap_or_default();
            card().title(copy::FC_TITLE()).meta(Prop::bind(word)).variant(CardVariant::Outline)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            blockquote().text(props.claim).cite(props.claimant).variant(BlockquoteVariant::Rail)
                        )
                        .child(
                            rating().label(copy::FC_SCALE()).value(props.verdict).total(5u32).step(copy::FC_STEP()).format(copy::FC_FORMAT()).disabled(true)
                                .variant(Prop::bind(move || match props.variant.get() { FactCheckBoxVariant::Pads => RatingVariant::Pads, FactCheckBoxVariant::Bars => RatingVariant::Bars }))
                        )
                        .child(
                            list().label(copy::FC_SOURCES()).items(props.sources).empty(copy::FC_NO_SOURCES()).variant(ListVariant::Index).size(Size::Small)
                                .on_select(move |i: &u32| cx.emit(FactCheckBoxEvent::Source(*i)))
                        )
                )
        })
    })
}
