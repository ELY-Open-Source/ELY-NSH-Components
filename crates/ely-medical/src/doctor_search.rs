//! 0837 DoctorSearch: finding a doctor: a search by name, specialty or clinic with recent searches, specialties as chips to narrow by, and the doctors that match with their line. (compose 3d84b62d)

use ely_nsh_base::{SearchBarEvent, SearchBarVariant, StackVariant, chip_select, list, search_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DoctorSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DoctorSearchProps {
    /// The doctors.
    #[prop(default)]
    pub doctors: Prop<Vec<SharedString>>,
    /// Each doctor's specialty and clinic.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The specialty chips.
    #[prop(default)]
    pub specialties: Prop<Vec<SharedString>>,
    /// Recent searches.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// Docked or inset search.
    #[prop(default)]
    pub variant: Prop<DoctorSearchVariant>,
}

/// The looks of [`DoctorSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DoctorSearchVariant {
    /// A docked search.
    #[default]
    Docked,
    /// An inset search.
    Inset,
}

/// What a [`DoctorSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DoctorSearchEvent {
    /// A search was run.
    #[args(scope, query)]
    Search(u32, String),
    /// A doctor was opened, by index in the full list.
    #[args(doctor)]
    Open(u32),
}

/// finding a doctor: a search by name, specialty or clinic with recent searches, specialties as chips to narrow by, and the doctors that match with their line.
#[component]
pub fn DoctorSearch(props: DoctorSearchProps, cx: Scope<DoctorSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let chips = signal(Vec::<String>::new());
            let hits = move || props.doctors.with(|d| props.details.with(|t| (0..d.len()).filter(|i| {
                let line = format!("{} {}", d[*i], t.get(*i).map(|x| x.as_ref()).unwrap_or("")).to_lowercase();
                let q = query.with(|q| q.trim().to_lowercase());
                (q.is_empty() || line.contains(&q)) && chips.with(|c| c.is_empty() || c.iter().any(|x| line.contains(&x.to_lowercase())))
            }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    search_bar().placeholder(copy::DS_PLACEHOLDER()).scopes(split(copy::DS_SCOPES())).scope_label(copy::DS_SCOPE()).submit(copy::DS_SUBMIT()).recent_heading(copy::DS_RECENT()).recent(props.recent).clear(copy::DS_CLEAR())
                        .variant(Prop::bind(move || match props.variant.get() { DoctorSearchVariant::Docked => SearchBarVariant::Docked, DoctorSearchVariant::Inset => SearchBarVariant::Inset }))
                        .on_search(move |e: &SearchBarEvent| { let SearchBarEvent::Search(scope, q) = e; query.set(q.clone()); cx.emit(DoctorSearchEvent::Search(*scope, q.clone())) })
                )
                .child(
                    chip_select().label(copy::DS_SPECIALTY()).items(props.specialties).value(Prop::bind(move || chips.with(|c| c.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| chips.set(v.clone()))
                )
                .child(
                    list().label(copy::DS_RESULTS()).empty(copy::DS_EMPTY())
                        .items(Prop::bind(move || { let k = hits(); props.doctors.with(|d| k.iter().map(|i| d[*i].clone()).collect::<Vec<_>>()) }))
                        .descriptions(Prop::bind(move || { let k = hits(); props.details.with(|d| k.iter().map(|i| d.get(*i).cloned().unwrap_or_default()).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| { if let Some(at) = hits().get(*i as usize) { cx.emit(DoctorSearchEvent::Open(*at as u32)) } })
                )
        })
    })
}
