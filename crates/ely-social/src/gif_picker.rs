//! 1859 GifPicker: moving pictures found by a search: trending terms as chips, the results in a masonry of cards, and a credit line for the source. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, CardGridVariant, ChipSelectVariant, SearchFieldVariant, Size, StackVariant, caption, card_grid, chip_select, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GifPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GifPickerProps {
    /// The trending terms.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// The titles of the results.
    #[prop(default)]
    pub results: Prop<Vec<SharedString>>,
    /// Where the results come from.
    #[prop(default)]
    pub source: Prop<SharedString>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<GifPickerVariant>,
}

/// The looks of [`GifPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GifPickerVariant {
    /// Masonry.
    #[default]
    Masonry,
    /// A grid.
    Grid,
}

/// What a [`GifPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GifPickerEvent {
    /// A search was made.
    #[args(query)]
    Search(String),
    /// A result was sent.
    #[args(result)]
    Pick(u32),
}

/// moving pictures found by a search: trending terms as chips, the results in a masonry of cards, and a credit line for the source.
#[component]
pub fn GifPicker(props: GifPickerProps, cx: Scope<GifPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<String>::new());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::GP_SEARCH()).placeholder(copy::GP_FIND()).clear(copy::GP_CLEAR()).variant(SearchFieldVariant::Outline)
                        .on_submit(move |v: &String| cx.emit(GifPickerEvent::Search(v.clone())))
                )
                .child(
                    chip_select().label(copy::GP_TRENDING()).items(props.terms).value(Prop::bind(move || picked.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).variant(ChipSelectVariant::Outline).size(Size::Small)
                        .on_change(move |v: &Vec<String>| { let last = v.iter().find(|t| !picked.get_untracked().contains(t)).cloned(); picked.set(v.clone()); if let Some(t) = last { cx.emit(GifPickerEvent::Search(t)) } })
                )
                .child(
                    card_grid().label(copy::GP_RESULTS()).titles(props.results).meta(Prop::bind(move || props.results.with(|r| vec![SharedString::from(copy::GP_KIND()); r.len()])))
                        .variant(Prop::bind(move || match props.variant.get() { GifPickerVariant::Masonry => CardGridVariant::Masonry, GifPickerVariant::Grid => CardGridVariant::Grid }))
                        .on_select(move |i: &u32| cx.emit(GifPickerEvent::Pick(*i)))
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::GP_CREDIT().replace("{source}", &props.source.get())))).variant(CaptionVariant::Note)
                )
        })
    })
}
