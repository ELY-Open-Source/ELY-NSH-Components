//! 2250 FirstArticle: first article inspection: the part and drawing, each characteristic's result against its specification, a signature to approve, and keys to approve or reject. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, DataTableVariant, HeadingVariant, SignaturePadVariant, Size, StackVariant, button, data_table, heading, signature_pad, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FirstArticle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FirstArticleProps {
    /// The part.
    #[prop(default)]
    pub part: Prop<SharedString>,
    /// The drawing and revision.
    #[prop(default)]
    pub drawing: Prop<SharedString>,
    /// Each characteristic: number, specification, result, verdict.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// A line or a grid to sign on.
    #[prop(default)]
    pub variant: Prop<FirstArticleVariant>,
}

/// The looks of [`FirstArticle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FirstArticleVariant {
    /// A signing line.
    #[default]
    Line,
    /// A signing grid.
    Grid,
}

/// What a [`FirstArticle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FirstArticleEvent {
    /// The article was approved.
    Approve,
    /// The article was rejected.
    Reject,
}

/// first article inspection: the part and drawing, each characteristic's result against its specification, a signature to approve, and keys to approve or reject.
#[component]
pub fn FirstArticle(props: FirstArticleProps, cx: Scope<FirstArticleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let signed = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.part).index(props.drawing).variant(HeadingVariant::Section)
                )
                .child(
                    data_table().label(copy::FA_TITLE()).columns(split(copy::FA_COLUMNS())).rows(props.rows).empty(copy::FA_EMPTY()).sort(copy::FA_SORT()).size(Size::Small).variant(DataTableVariant::Ledger)
                )
                .child(
                    signature_pad().label(copy::FA_SIGN()).prompt(copy::FA_SIGN_HINT()).clear(copy::FA_SIGN_CLEAR()).undo(copy::FA_SIGN_UNDO()).signed(copy::FA_SIGNED()).baseline(copy::FA_BASELINE())
                        .variant(Prop::bind(move || match props.variant.get() { FirstArticleVariant::Line => SignaturePadVariant::Line, FirstArticleVariant::Grid => SignaturePadVariant::Grid }))
                        .on_change(move |n: &u32| signed.set(*n))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::FA_REJECT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(FirstArticleEvent::Reject))
                        )
                        .child(
                            button().label(copy::FA_APPROVE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || signed.get() == 0)).on_press(move || cx.emit(FirstArticleEvent::Approve))
                        )
                )
        })
    })
}
