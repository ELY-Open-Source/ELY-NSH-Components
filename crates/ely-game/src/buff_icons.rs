//! 2083 BuffIcons: the effects on the player as keys, each with what it does on hover and the seconds it lasts, the harmful ones marked. (compose d6285785)

use ely_nsh_base::{CaptionVariant, Size, StackVariant, TooltipVariant, caption, label, stack, tooltip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BuffIcons`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BuffIconsProps {
    /// The effects.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// What each does.
    #[prop(default)]
    pub effects: Prop<Vec<SharedString>>,
    /// Seconds each lasts.
    #[prop(default)]
    pub seconds: Prop<Vec<f64>>,
    /// Which effects are harmful.
    #[prop(default)]
    pub harmful: Prop<Vec<u32>>,
    /// Ink or outlined hints.
    #[prop(default)]
    pub variant: Prop<BuffIconsVariant>,
}

/// The looks of [`BuffIcons`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BuffIconsVariant {
    /// Ink hints.
    #[default]
    Ink,
    /// Outlined hints.
    Outline,
}

/// the effects on the player as keys, each with what it does on hover and the seconds it lasts, the harmful ones marked.
#[component]
pub fn BuffIcons(props: BuffIconsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || stack().variant(StackVariant::Row).children(props.names.get().into_iter().enumerate().map(move |(i, n)| {
              let bad = props.harmful.with(|h| h.contains(&(i as u32)));
              let s = props.seconds.with(|s| s.get(i).copied().unwrap_or(0.0));
              stack().variant(StackVariant::Column)
                .child(tooltip().label(n).text(props.effects.with(|e| e.get(i).cloned().unwrap_or_default())).size(Size::Small)
                  .variant(match props.variant.get() { BuffIconsVariant::Ink => TooltipVariant::Ink, BuffIconsVariant::Outline => TooltipVariant::Outline }))
                .child(caption().text(SharedString::from(if bad { copy::BI_HARMFUL() } else { copy::BI_SECONDS() }.replace("{s}", &format!("{s:.0}")))).variant(CaptionVariant::Note))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    label().text(copy::BI_TITLE()).note(Prop::bind(move || SharedString::from(copy::BI_COUNT().replace("{n}", &props.names.with(|n| n.len()).to_string()))))
                )
                .child(
                    rows
                )
        })
    })
}
