//! 1322 SamplerZones: the samples mapped across a sampler's keys: a table of zones with their sample, key range and root, and a keyboard to audition them. (compose 39f40aa2)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, data_table, keyboard, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SamplerZones`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SamplerZonesProps {
    /// Each zone's sample.
    #[prop(default)]
    pub samples: Prop<Vec<SharedString>>,
    /// Each zone's lowest MIDI note.
    #[prop(default)]
    pub lows: Prop<Vec<u32>>,
    /// Each zone's highest MIDI note.
    #[prop(default)]
    pub highs: Prop<Vec<u32>>,
    /// Each zone's root MIDI note.
    #[prop(default)]
    pub roots: Prop<Vec<u32>>,
    /// Ledger or striped table.
    #[prop(default)]
    pub variant: Prop<SamplerZonesVariant>,
}

/// The looks of [`SamplerZones`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SamplerZonesVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// A striped table.
    Striped,
}

/// What a [`SamplerZones`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SamplerZonesEvent {
    /// A zone was chosen.
    #[args(zone)]
    Select(u32),
    /// A key was played.
    #[args(pitch)]
    Note(u32),
}

/// the samples mapped across a sampler's keys: a table of zones with their sample, key range and root, and a keyboard to audition them.
#[component]
pub fn SamplerZones(props: SamplerZonesProps, cx: Scope<SamplerZonesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let name = |n: u32| { let k = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]; format!("{}{}", k[(n % 12) as usize], n as i32 / 12 - 1) };
            let rows = move || props.samples.with(|s| s.iter().enumerate().map(|(i, x)| { let at = |v: Vec<u32>| v.get(i).copied().unwrap_or(60); vec![x.clone(), SharedString::from(format!("{}–{}", name(at(props.lows.get())), name(at(props.highs.get())))), SharedString::from(name(at(props.roots.get())))] }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::SZ_TABLE()).columns(split(copy::SZ_COLUMNS())).rows(Prop::bind(rows)).empty(copy::SZ_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SamplerZonesVariant::Ledger => DataTableVariant::Ledger, SamplerZonesVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(SamplerZonesEvent::Select(*i)))
                )
                .child(
                    keyboard().label(copy::SZ_KEYS()).value(3).labels(split(copy::SZ_KEY_WORDS())).size(Size::Small).on_note_on(move |n: &u32| cx.emit(SamplerZonesEvent::Note(*n)))
                )
        })
    })
}
