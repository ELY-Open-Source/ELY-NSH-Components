//! 1880 BookmarkButton: a save key that fills while saved and a folder key opening the collections; saving drops a notice with an undo key. (compose 514165b9)

use ely_nsh_base::{ActionSheetVariant, IconButtonVariant, IconGlyph, Size, StackVariant, ToastVariant, ToggleButtonVariant, action_sheet, icon_button, stack, toast, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BookmarkButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BookmarkButtonProps {
    /// It is saved.
    #[prop(default)]
    pub saved: Prop<bool>,
    /// The collections it can go in.
    #[prop(default)]
    pub collections: Prop<Vec<SharedString>>,
    /// An ink or accent fill while saved.
    #[prop(default)]
    pub variant: Prop<BookmarkButtonVariant>,
}

/// The looks of [`BookmarkButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BookmarkButtonVariant {
    /// An ink fill.
    #[default]
    Ink,
    /// An accent fill.
    Accent,
}

/// What a [`BookmarkButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BookmarkButtonEvent {
    /// The save changed.
    #[args(saved)]
    Save(bool),
    /// It was saved to a collection.
    #[args(collection)]
    Collection(u32),
}

/// a save key that fills while saved and a folder key opening the collections; saving drops a notice with an undo key.
#[component]
pub fn BookmarkButton(props: BookmarkButtonProps, cx: Scope<BookmarkButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.saved.get_untracked());
            effect(move || on.set(props.saved.get()));
            let notice = signal(false);
            let picking = signal(false);
            let set = move |v: bool| { on.set(v); notice.set(v); cx.emit(BookmarkButtonEvent::Save(v)) };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().pressed(Prop::bind(move || on.get())).size(Size::Small)
                                .label(Prop::bind(move || SharedString::from(if on.get() { copy::BB_SAVED() } else { copy::BB_SAVE() })))
                                .variant(Prop::bind(move || match props.variant.get() { BookmarkButtonVariant::Ink => ToggleButtonVariant::Ink, BookmarkButtonVariant::Accent => ToggleButtonVariant::Accent }))
                                .on_change(move |v: &bool| set(*v))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Folder).label(copy::BB_MORE()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || picking.set(true))
                        )
                )
                .child(
                    action_sheet().open(Prop::bind(move || picking.get())).title(copy::BB_MORE()).actions(props.collections).cancel(copy::BB_DISMISS()).variant(ActionSheetVariant::Grouped)
                        .on_select(move |i: &u32| { picking.set(false); set(true); cx.emit(BookmarkButtonEvent::Collection(*i)) })
                        .on_cancel(move || picking.set(false))
                )
                .child(
                    toast().open(notice).title(copy::BB_NOTICE()).action(copy::BB_UNDO()).dismiss(copy::BB_DISMISS()).variant(ToastVariant::Snack)
                        .on_action(move || set(false))
                        .on_close(move || notice.set(false))
                )
        })
    })
}
