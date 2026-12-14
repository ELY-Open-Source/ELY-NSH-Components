//! 2144 SeasonPass: the season: its name and the time left, the pass level with experience toward the next, this week's challenges with their progress, and a key to get the premium pass. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CountdownVariant, ListVariant, PanelVariant, Size, button, countdown, list, panel, progress_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SeasonPass`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SeasonPassProps {
    /// The season's name.
    #[prop(default)]
    pub season: Prop<SharedString>,
    /// When it ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// The pass level.
    #[prop(default)]
    pub level: Prop<u32>,
    /// Experience toward the next level, 0 to 100.
    #[prop(default)]
    pub xp: Prop<f64>,
    /// This week's challenges.
    #[prop(default)]
    pub challenges: Prop<Vec<SharedString>>,
    /// How far each challenge is.
    #[prop(default)]
    pub progress: Prop<Vec<SharedString>>,
    /// Whether the premium pass is owned.
    #[prop(default)]
    pub premium: Prop<bool>,
    /// Segments or inline time.
    #[prop(default)]
    pub variant: Prop<SeasonPassVariant>,
}

/// The looks of [`SeasonPass`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SeasonPassVariant {
    /// Segments.
    #[default]
    Segments,
    /// Inline.
    Inline,
}

/// What a [`SeasonPass`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SeasonPassEvent {
    /// The premium key was pressed.
    Upgrade,
}

/// the season: its name and the time left, the pass level with experience toward the next, this week's challenges with their progress, and a key to get the premium pass.
#[component]
pub fn SeasonPass(props: SeasonPassProps, cx: Scope<SeasonPassEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.season).variant(PanelVariant::Ruled)
                .meta(Prop::bind(move || SharedString::from(copy::SP_LEVEL().replace("{n}", &props.level.get().to_string()))))
                .child(
                    countdown().label(copy::SP_ENDS()).target(props.ends).units(split(copy::SP_UNITS())).done(copy::SP_OVER()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SeasonPassVariant::Segments => CountdownVariant::Segments, SeasonPassVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    progress_bar().label(copy::SP_XP()).value(props.xp).format(copy::SP_PERCENT())
                )
                .child(
                    list().label(copy::SP_CHALLENGES()).items(props.challenges).descriptions(props.progress).empty(copy::SP_NONE()).variant(ListVariant::Rows).size(Size::Small)
                )
                .child(
                    button().variant(ButtonVariant::Accent).disabled(props.premium)
                        .label(Prop::bind(move || SharedString::from(if props.premium.get() { copy::SP_OWNED() } else { copy::SP_UPGRADE() })))
                        .on_press(move || cx.emit(SeasonPassEvent::Upgrade))
                )
        })
    })
}
