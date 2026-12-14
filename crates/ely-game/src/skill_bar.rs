//! 2081 SkillBar: the skills on number keys: each key with its skill, the key to press, and the ones cooling down dimmed with seconds left. (compose d6285785)

use ely_nsh_base::{CaptionVariant, KeyCapVariant, PanelVariant, Size, StackVariant, caption, key_cap, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SkillBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SkillBarProps {
    /// The skills, in slot order.
    #[prop(default)]
    pub skills: Prop<Vec<SharedString>>,
    /// Seconds left before each is ready; 0 is ready.
    #[prop(default)]
    pub cooldowns: Prop<Vec<f64>>,
    /// Outline or solid keys.
    #[prop(default)]
    pub variant: Prop<SkillBarVariant>,
}

/// The looks of [`SkillBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SkillBarVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`SkillBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SkillBarEvent {
    /// A ready skill was pressed.
    #[args(slot)]
    Cast(u32),
}

/// the skills on number keys: each key with its skill, the key to press, and the ones cooling down dimmed with seconds left.
#[component]
pub fn SkillBar(props: SkillBarProps, cx: Scope<SkillBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let keys = dynamic(move || stack().variant(StackVariant::Row).children(props.skills.get().into_iter().enumerate().map(move |(i, s)| { let i = i as u32;
              let wait = props.cooldowns.with(|c| c.get(i as usize).copied().unwrap_or(0.0));
              stack().variant(StackVariant::Column)
                .child(key_cap().label(s).size(Size::Large)
                  .variant(match props.variant.get() { SkillBarVariant::Outline => KeyCapVariant::Outline, SkillBarVariant::Solid => KeyCapVariant::Primary })
                  .on_press(move || if wait <= 0.0 { cx.emit(SkillBarEvent::Cast(i)) }))
                .child(caption().text(if wait > 0.0 { SharedString::from(copy::SK_WAIT().replace("{s}", &format!("{wait:.0}"))) } else { SharedString::from((i + 1).to_string()) }).variant(CaptionVariant::Note))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            panel().title(copy::SK_TITLE()).variant(PanelVariant::Inset)
                .child(
                    keys
                )
        })
    })
}
