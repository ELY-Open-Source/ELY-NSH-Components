//! 1248 RegionSelector: choosing where to deploy: a switch between continents, that continent's regions with their measured latency, and a line naming the chosen region. (compose 82517136)

use ely_nsh_base::{ListBoxVariant, SelectItem, Size, StackVariant, TextVariant, list_box, segmented_control, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RegionSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RegionSelectorProps {
    /// The continents.
    #[prop(default)]
    pub continents: Prop<Vec<SharedString>>,
    /// The region codes.
    #[prop(default)]
    pub regions: Prop<Vec<SharedString>>,
    /// Each region's continent.
    #[prop(default)]
    pub owners: Prop<Vec<u32>>,
    /// Each region's latency from here in milliseconds.
    #[prop(default)]
    pub latencies: Prop<Vec<f64>>,
    /// The chosen region's code.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Outline or quiet list.
    #[prop(default)]
    pub variant: Prop<RegionSelectorVariant>,
}

/// The looks of [`RegionSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RegionSelectorVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Quiet.
    Quiet,
}

/// What a [`RegionSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RegionSelectorEvent {
    /// Another region was chosen.
    #[args(region)]
    Change(String),
}

/// choosing where to deploy: a switch between continents, that continent's regions with their measured latency, and a line naming the chosen region.
#[component]
pub fn RegionSelector(props: RegionSelectorProps, cx: Scope<RegionSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let place = signal(0u32);
            let chosen = signal(props.value.get_untracked().to_string());
            effect(move || chosen.set(props.value.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::RG_CONTINENT()).items(props.continents).value(Prop::bind(move || place.get())).size(Size::Small).on_change(move |i: &u32| place.set(*i))
                )
                .child(
                    list_box().label(copy::RG_REGIONS()).size(Size::Small).value(Prop::bind(move || Some(SharedString::from(chosen.get()))))
                        .items(Prop::bind(move || props.regions.with(|r| props.owners.with(|o| props.latencies.with(|l| (0..r.len()).filter(|i| o.get(*i).copied().unwrap_or(0) == place.get()).map(|i| SelectItem::new(r[i].clone(), SharedString::from(copy::RG_LINE().replace("{region}", &r[i]).replace("{ms}", &format!("{:.0}", l.get(i).copied().unwrap_or(0.0)))))).collect::<Vec<_>>())))))
                        .variant(Prop::bind(move || match props.variant.get() { RegionSelectorVariant::Outline => ListBoxVariant::Outline, RegionSelectorVariant::Quiet => ListBoxVariant::Quiet }))
                        .on_change(move |v: &String| { chosen.set(v.clone()); cx.emit(RegionSelectorEvent::Change(v.clone())) })
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::RG_CHOSEN().replace("{region}", &chosen.get()))))
                )
        })
    })
}
