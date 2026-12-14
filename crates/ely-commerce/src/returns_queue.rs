//! 0701 ReturnsQueue: returns waiting on the shop as a table; a row opens its reason and photos below, with keys to approve the refund or reject it. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, DataTableVariant, ImageGalleryVariant, StackVariant, TextVariant, button, data_table, image_gallery, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReturnsQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReturnsQueueProps {
    /// Each return: number, order, product, reason.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The opened return's photos.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// Each return's note from the shopper.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Outlined or striped table.
    #[prop(default)]
    pub variant: Prop<ReturnsQueueVariant>,
}

/// The looks of [`ReturnsQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReturnsQueueVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`ReturnsQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReturnsQueueEvent {
    /// A return was opened.
    #[args(index)]
    Open(u32),
    /// A return was approved or rejected.
    #[args(index, approve)]
    Decide(u32, bool),
}

/// returns waiting on the shop as a table; a row opens its reason and photos below, with keys to approve the refund or reject it.
#[component]
pub fn ReturnsQueue(props: ReturnsQueueProps, cx: Scope<ReturnsQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(None::<u32>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let detail = dynamic(move || match open.get() {
                Some(i) => stack().variant(StackVariant::Column)
                    .child(text().text(props.notes.with(|n| n.get(i as usize).cloned().unwrap_or_default())).variant(TextVariant::Body))
                    .child(image_gallery().label(copy::RQ_PHOTOS()).images(props.photos.get()).labels(split(copy::RQ_PHOTO_WORDS())).variant(ImageGalleryVariant::Strip))
                    .child(stack().variant(StackVariant::Row)
                        .child(button().label(copy::RQ_APPROVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ReturnsQueueEvent::Decide(i, true))))
                        .child(button().label(copy::RQ_REJECT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ReturnsQueueEvent::Decide(i, false)))))
                    .into_element(),
                None => text().text(copy::RQ_HINT()).variant(TextVariant::Muted).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::RQ_TABLE()).columns(split(copy::RQ_COLUMNS())).rows(props.rows).empty(copy::RQ_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { ReturnsQueueVariant::Outline => DataTableVariant::Outline, ReturnsQueueVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| { open.set(Some(*i)); cx.emit(ReturnsQueueEvent::Open(*i)) })
                )
                .child(
                    detail
                )
        })
    })
}
