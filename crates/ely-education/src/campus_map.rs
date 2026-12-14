//! 1016 CampusMap: finding a place on campus: the campus plan, a search over places, chips for buildings, food, sport and services, the places that match, and the one chosen with its hours and directions. (compose 0ca0a536)

use ely_nsh_base::{CalloutVariant, ChipSelectVariant, ImageVariant, Size, StackVariant, callout, chip_select, image, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CampusMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CampusMapProps {
    /// The campus plan.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The places.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Each place's kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each place's hours and how to get there.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Framed or bleeding plan.
    #[prop(default)]
    pub variant: Prop<CampusMapVariant>,
}

/// The looks of [`CampusMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CampusMapVariant {
    /// A framed plan.
    #[default]
    Frame,
    /// An edge-to-edge plan.
    Bleed,
}

/// What a [`CampusMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CampusMapEvent {
    /// A place was chosen, by index in the full list.
    #[args(place)]
    Select(u32),
}

/// finding a place on campus: the campus plan, a search over places, chips for buildings, food, sport and services, the places that match, and the one chosen with its hours and directions.
#[component]
pub fn CampusMap(props: CampusMapProps, cx: Scope<CampusMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let picked = signal(Vec::<String>::new());
            let at = signal(None::<usize>);
            let kinds = move || { let mut k: Vec<SharedString> = Vec::new(); for x in props.kinds.get() { if !k.contains(&x) { k.push(x) } } k };
            let keep = move || props.places.with(|p| props.kinds.with(|k| { let q = query.with(|q| q.trim().to_lowercase());
                (0..p.len()).filter(|i| (q.is_empty() || p[*i].to_lowercase().contains(&q)) && picked.with(|s| s.is_empty() || k.get(*i).is_some_and(|x| s.iter().any(|y| y.as_str() == x.as_ref())))).collect::<Vec<_>>() }));
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.src).alt(copy::CM_PLAN()).fallback(copy::CM_NO_PLAN()).ratio(1.6)
                        .variant(Prop::bind(move || match props.variant.get() { CampusMapVariant::Frame => ImageVariant::Frame, CampusMapVariant::Bleed => ImageVariant::Bleed }))
                )
                .child(
                    search_field().label(copy::CM_SEARCH()).placeholder(copy::CM_PLACEHOLDER()).clear(copy::CM_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    chip_select().label(copy::CM_KINDS()).items(Prop::bind(kinds)).variant(ChipSelectVariant::Outline).size(Size::Small).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    list().label(copy::CM_LABEL()).empty(copy::CM_EMPTY()).size(Size::Small)
                        .items(Prop::bind(move || { let k = keep(); props.places.with(|p| k.iter().map(|i| p[*i].clone()).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { at.set(Some(*x)); cx.emit(CampusMapEvent::Select(*x as u32)) } })
                )
                .child(
                    callout().title(Prop::bind(move || at.get().and_then(|i| props.places.with(|p| p.get(i).cloned())).unwrap_or_else(|| SharedString::from(copy::CM_PICK()))))
                        .body(Prop::bind(move || at.get().and_then(|i| props.notes.with(|n| n.get(i).cloned())).unwrap_or_default())).variant(CalloutVariant::Note)
                )
        })
    })
}
