//! 1218 EndpointList: an API's endpoints under sticky tag bands: a find field over paths, each endpoint as its method and path, and a count of what matches. (compose 849b3d11)

use ely_nsh_base::{Size, StackVariant, StickyHeaderVariant, TextVariant, search_field, stack, sticky_header, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EndpointList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EndpointListProps {
    /// The tags, one band each.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// Each endpoint's tag.
    #[prop(default)]
    pub owners: Prop<Vec<u32>>,
    /// Each endpoint's method: 0 GET, 1 POST, 2 PUT, 3 PATCH, 4 DELETE.
    #[prop(default)]
    pub methods: Prop<Vec<u32>>,
    /// Each endpoint's path.
    #[prop(default)]
    pub paths: Prop<Vec<SharedString>>,
    /// Bands or rules.
    #[prop(default)]
    pub variant: Prop<EndpointListVariant>,
}

/// The looks of [`EndpointList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EndpointListVariant {
    /// Bands.
    #[default]
    Band,
    /// Rules.
    Rule,
}

/// What a [`EndpointList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EndpointListEvent {
    /// An endpoint was opened: its index.
    #[args(endpoint)]
    Select(u32),
}

/// an API's endpoints under sticky tag bands: a find field over paths, each endpoint as its method and path, and a count of what matches.
#[component]
pub fn EndpointList(props: EndpointListProps, cx: Scope<EndpointListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let keep = move || props.paths.with(|p| props.owners.with(|o| { let mut v = (0..p.len()).filter(|i| query.with(|q| q.is_empty() || p[*i].to_lowercase().contains(&q.to_lowercase()))).collect::<Vec<_>>(); v.sort_by_key(|i| o.get(*i).copied().unwrap_or(0)); v }));
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::EL_FIND()).placeholder(copy::EL_FIND_HINT()).clear(copy::EL_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                )
                .child(
                    sticky_header().label(copy::EL_LABEL()).sections(props.tags)
                        .counts(Prop::bind(move || props.tags.with(|t| props.owners.with(|o| (0..t.len() as u32).map(|g| keep().into_iter().filter(|i| o.get(*i).copied().unwrap_or(0) == g).count() as u32).collect::<Vec<_>>()))))
                        .rows(Prop::bind(move || props.paths.with(|p| props.methods.with(|m| keep().into_iter().map(|i| SharedString::from(format!("{} {}", ely_nsh_base::copy::parts(copy::AB_METHODS()).into_iter().nth(m.get(i).copied().unwrap_or(0).min(4) as usize).unwrap_or_default(), p[i]))).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { EndpointListVariant::Band => StickyHeaderVariant::Band, EndpointListVariant::Rule => StickyHeaderVariant::Rule }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { cx.emit(EndpointListEvent::Select(*x as u32)) } })
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::EL_COUNT().replace("{n}", &keep().len().to_string()))))
                )
        })
    })
}
