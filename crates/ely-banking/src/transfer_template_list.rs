//! 0512 TransferTemplateList: saved transfers as cards, payee and amount on each, used with a press; a new template one key below. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, CardGridVariant, StackVariant, button, card_grid, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransferTemplateList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransferTemplateListProps {
    /// Each template's name.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each template's payee and amount.
    #[prop(default)]
    pub meta: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<TransferTemplateListVariant>,
}

/// The looks of [`TransferTemplateList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransferTemplateListVariant {
    /// An even grid.
    #[default]
    Grid,
    /// Masonry columns.
    Masonry,
}

/// What a [`TransferTemplateList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransferTemplateListEvent {
    /// A template was used.
    #[args(index)]
    Use(u32),
    /// A new template was asked for.
    New,
}

/// saved transfers as cards, payee and amount on each, used with a press; a new template one key below.
#[component]
pub fn TransferTemplateList(props: TransferTemplateListProps, cx: Scope<TransferTemplateListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    card_grid().label(copy::TT_LABEL()).titles(props.titles).meta(props.meta)
                        .variant(Prop::bind(move || match props.variant.get() { TransferTemplateListVariant::Grid => CardGridVariant::Grid, TransferTemplateListVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(TransferTemplateListEvent::Use(*i)))
                )
                .child(
                    button().label(copy::TT_NEW()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(TransferTemplateListEvent::New))
                )
        })
    })
}
