//! 2119 TalentTree: talents in tiers: each tier opens once enough points are spent in the ones above, each talent a key to learn it, and the points spent shown on a bar. (compose d6285785)

use ely_nsh_base::{CaptionVariant, Size, StackVariant, ToggleButtonVariant, caption, led_bar, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TalentTree`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TalentTreeProps {
    /// The talents, three per tier, top tier first.
    #[prop(default)]
    pub talents: Prop<Vec<SharedString>>,
    /// The talents learned.
    #[prop(default)]
    pub learned: Prop<Vec<u32>>,
    /// Points still to spend.
    #[prop(default)]
    pub points: Prop<u32>,
    /// Ink or accent keys.
    #[prop(default)]
    pub variant: Prop<TalentTreeVariant>,
}

/// The looks of [`TalentTree`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TalentTreeVariant {
    /// Ink keys.
    #[default]
    Ink,
    /// Accent keys.
    Accent,
}

/// What a [`TalentTree`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TalentTreeEvent {
    /// A talent was learned.
    #[args(talent)]
    Learn(u32),
}

/// talents in tiers: each tier opens once enough points are spent in the ones above, each talent a key to learn it, and the points spent shown on a bar.
#[component]
pub fn TalentTree(props: TalentTreeProps, cx: Scope<TalentTreeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tiers = dynamic(move || stack().variant(StackVariant::Column).children(props.talents.get().chunks(3).enumerate().map(|(t, row)| {
              let open = props.learned.with(|l| l.len()) >= t * 2;
              stack().variant(StackVariant::Row)
                .child(caption().text(SharedString::from(copy::TT_TIER().replace("{n}", &(t + 1).to_string()))).variant(CaptionVariant::Figure))
                .children(row.iter().enumerate().map(|(k, name)| { let n = (t * 3 + k) as u32;
                  toggle_button().label(name.clone()).size(Size::Small).pressed(props.learned.with(|l| l.contains(&n))).disabled(!open || (props.points.get() == 0 && !props.learned.with(|l| l.contains(&n))))
                    .variant(match props.variant.get() { TalentTreeVariant::Ink => ToggleButtonVariant::Ink, TalentTreeVariant::Accent => ToggleButtonVariant::Accent })
                    .on_change(move |v: &bool| if *v { cx.emit(TalentTreeEvent::Learn(n)) }).into_element()
                }).collect::<Vec<_>>())
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    led_bar().label(copy::TT_SPENT()).segments(12u32).readout(copy::TT_READOUT())
                        .value(Prop::bind(move || { let l = props.learned.with(|l| l.len()) as f32; let all = l + props.points.get() as f32; if all == 0.0 { 0.0 } else { l / all } }))
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::TT_POINTS().replace("{n}", &props.points.get().to_string())))).variant(CaptionVariant::Note)
                )
                .child(
                    tiers
                )
        })
    })
}
