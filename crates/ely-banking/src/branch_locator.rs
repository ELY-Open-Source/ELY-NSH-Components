//! 0585 BranchLocator: finding a branch: searched by name or area, filtered by service, listed with distance, the picked one's address and hours shown with directions. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, DescriptionListVariant, ListVariant, Size, StackVariant, button, chip_select, description_list, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BranchLocator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BranchLocatorProps {
    /// Each branch's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each branch's distance, as the caller writes it.
    #[prop(default)]
    pub distances: Prop<Vec<SharedString>>,
    /// The services each branch offers.
    #[prop(default)]
    pub services: Prop<Vec<Vec<SharedString>>>,
    /// Address, hours and phone per branch.
    #[prop(default)]
    pub details: Prop<Vec<Vec<SharedString>>>,
    /// Plain or numbered rows.
    #[prop(default)]
    pub variant: Prop<BranchLocatorVariant>,
}

/// The looks of [`BranchLocator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BranchLocatorVariant {
    /// Plain rows.
    #[default]
    Rows,
    /// Numbered rows.
    Index,
}

/// What a [`BranchLocator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BranchLocatorEvent {
    /// Directions to a branch were asked for.
    #[args(index)]
    Directions(u32),
}

/// finding a branch: searched by name or area, filtered by service, listed with distance, the picked one's address and hours shown with directions.
#[component]
pub fn BranchLocator(props: BranchLocatorProps, cx: Scope<BranchLocatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let wanted = signal(Vec::<String>::new());
            let picked = signal(0usize);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kept = move || props.names.with(|n| n.iter().enumerate().filter(|(i, name)| query.with(|q| name.to_lowercase().contains(&q.to_lowercase()))
                && wanted.with(|w| w.iter().all(|s| props.services.with(|sv| sv.get(*i).is_some_and(|have| have.iter().any(|h| h.as_str() == s.as_str())))))).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::BR_SEARCH()).placeholder(copy::BR_PLACEHOLDER()).clear(copy::BR_CLEAR()).value(Prop::bind(move || SharedString::from(query.get())))
                        .on_change(move |q: &String| query.set(q.clone()))
                )
                .child(
                    chip_select().label(copy::BR_SERVICES()).items(split(copy::BR_SERVICE_NAMES())).variant(ChipSelectVariant::Accent).size(Size::Small)
                        .value(Prop::bind(move || wanted.with(|w| w.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>())))
                        .on_change(move |v: &Vec<String>| wanted.set(v.clone()))
                )
                .child(
                    list().label(copy::BR_LABEL()).empty(copy::BR_EMPTY())
                        .items(Prop::bind(move || props.names.with(|n| kept().into_iter().map(|i| n[i].clone()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.distances.with(|d| kept().into_iter().map(|i| d.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { BranchLocatorVariant::Rows => ListVariant::Rows, BranchLocatorVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| if let Some(at) = kept().get(*i as usize) { picked.set(*at) })
                )
                .child(
                    description_list().title(copy::BR_BRANCH()).terms(split(copy::BR_DETAIL_NAMES())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || props.details.with(|d| d.get(picked.get()).cloned().unwrap_or_default())))
                )
                .child(
                    button().label(copy::BR_DIRECTIONS()).variant(ButtonVariant::Outline).on_press(move || cx.emit(BranchLocatorEvent::Directions(picked.get() as u32)))
                )
        })
    })
}
