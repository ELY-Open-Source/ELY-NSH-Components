//! 2576 SkillLibrary: the skills an agent can load: a search, the categories to filter by, and a card for each skill with what it does. (compose 56501100)

use ely_nsh_base::{CardGridVariant, Size, StackVariant, card_grid, chip_select, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SkillLibrary`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SkillLibraryProps {
    /// Each skill.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// What each does.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The categories.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<SkillLibraryVariant>,
}

/// The looks of [`SkillLibrary`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SkillLibraryVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`SkillLibrary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SkillLibraryEvent {
    /// A skill was opened.
    #[args(skill)]
    Open(u32),
    /// The categories were picked.
    #[args(categories)]
    Filter(Vec<String>),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// the skills an agent can load: a search, the categories to filter by, and a card for each skill with what it does.
#[component]
pub fn SkillLibrary(props: SkillLibraryProps, cx: Scope<SkillLibraryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::SL_SEARCH()).placeholder(copy::SL_HINT()).clear(copy::SL_CLEAR()).size(Size::Small).on_submit(move |q: &String| cx.emit(SkillLibraryEvent::Search(q.clone())))
                )
                .child(
                    chip_select().label(copy::SL_CATEGORIES()).items(props.categories).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(SkillLibraryEvent::Filter(v.clone())))
                )
                .child(
                    card_grid().label(copy::SL_TITLE()).titles(props.names).meta(props.notes)
                        .variant(Prop::bind(move || match props.variant.get() { SkillLibraryVariant::Grid => CardGridVariant::Grid, SkillLibraryVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(SkillLibraryEvent::Open(*i)))
                )
        })
    })
}
