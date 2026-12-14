//! 2514 LibraryCatalog: the library catalogue: a field to search it, the matching books with their authors, the chosen book's details, and a reserve key while copies exist. (compose 13cd6e1b)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, SearchFieldVariant, StackVariant, button, description_list, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LibraryCatalog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LibraryCatalogProps {
    /// The books.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each book's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// Each book's year, shelf mark and copies free.
    #[prop(default)]
    pub details: Prop<Vec<Vec<SharedString>>>,
    /// Copies free of each book.
    #[prop(default)]
    pub free: Prop<Vec<u32>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<LibraryCatalogVariant>,
}

/// The looks of [`LibraryCatalog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LibraryCatalogVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`LibraryCatalog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LibraryCatalogEvent {
    /// A book was reserved.
    #[args(book)]
    Reserve(u32),
}

/// the library catalogue: a field to search it, the matching books with their authors, the chosen book's details, and a reserve key while copies exist.
#[component]
pub fn LibraryCatalog(props: LibraryCatalogProps, cx: Scope<LibraryCatalogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(SharedString::default());
            let at = signal(0usize);
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let shown = move || { let q = query.get().to_lowercase(); props.titles.with(|t| (0..t.len()).filter(|i| t[*i].to_lowercase().contains(&q) || props.authors.with(|a| cell(a, *i).to_lowercase().contains(&q))).collect::<Vec<_>>()) };
            let pick = |v: &Vec<SharedString>, ix: Vec<usize>| ix.into_iter().map(|i| v.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::LC_FIND()).value(Prop::bind(move || query.get())).placeholder(copy::LC_FIND_HINT()).clear(copy::LC_CLEAR()).variant(SearchFieldVariant::Outline)
                        .on_change(move |v: &String| query.set(SharedString::from(v.clone())))
                )
                .child(
                    list().label(copy::LC_BOOKS()).items(Prop::bind(move || props.titles.with(|t| pick(t, shown())))).descriptions(Prop::bind(move || props.authors.with(|a| pick(a, shown())))).empty(copy::LC_NONE())
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { at.set(*n) })
                )
                .child(
                    description_list().title(Prop::bind(move || props.titles.with(|t| cell(t, at.get())))).terms(split(copy::LC_TERMS())).details(Prop::bind(move || props.details.with(|d| d.get(at.get()).cloned().unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { LibraryCatalogVariant::Rows => DescriptionListVariant::Rows, LibraryCatalogVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    button().label(copy::LC_RESERVE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.free.with(|f| f.get(at.get()).copied().unwrap_or(0)) == 0))
                        .on_press(move || cx.emit(LibraryCatalogEvent::Reserve(at.get() as u32)))
                )
        })
    })
}
