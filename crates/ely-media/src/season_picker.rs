//! 1990 SeasonPicker: choosing a season: a list of the seasons with the year each aired, and the episode count of the one chosen. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, SelectItem, SelectVariant, Size, StackVariant, badge, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SeasonPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SeasonPickerProps {
    /// The seasons.
    #[prop(default)]
    pub seasons: Prop<Vec<SharedString>>,
    /// The year each aired.
    #[prop(default)]
    pub years: Prop<Vec<SharedString>>,
    /// How many episodes each has.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The chosen season.
    #[prop(default)]
    pub value: Prop<u32>,
    /// An outline or quiet box.
    #[prop(default)]
    pub variant: Prop<SeasonPickerVariant>,
}

/// The looks of [`SeasonPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SeasonPickerVariant {
    /// An outline box.
    #[default]
    Outline,
    /// A quiet box.
    Quiet,
}

/// What a [`SeasonPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SeasonPickerEvent {
    /// The season changed.
    #[args(season)]
    Change(u32),
}

/// choosing a season: a list of the seasons with the year each aired, and the episode count of the one chosen.
#[component]
pub fn SeasonPicker(props: SeasonPickerProps, cx: Scope<SeasonPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.value.get_untracked());
            effect(move || at.set(props.value.get()));
            stack().variant(StackVariant::Row)
                .child(
                    select().label(copy::SP_LABEL()).placeholder(copy::SP_HINT()).clear("").size(Size::Small)
                        .items(Prop::bind(move || props.seasons.with(|s| s.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), SharedString::from(format!("{n} · {}", props.years.with(|y| y.get(i).cloned().unwrap_or_default()))))).collect::<Vec<_>>())))
                        .value(Prop::bind(move || Some(SharedString::from(at.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { SeasonPickerVariant::Outline => SelectVariant::Outline, SeasonPickerVariant::Quiet => SelectVariant::Quiet }))
                        .on_change(move |v: &String| { let i = v.parse().unwrap_or(0); at.set(i); cx.emit(SeasonPickerEvent::Change(i)) })
                )
                .child(
                    badge().variant(BadgeVariant::Outline).size(Size::Small)
                        .label(Prop::bind(move || SharedString::from(copy::SP_COUNT().replace("{n}", &props.counts.with(|c| c.get(at.get() as usize).copied().unwrap_or(0)).to_string()))))
                )
        })
    })
}
