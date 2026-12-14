//! 2117 CharacterSheet: a character at a glance: portrait, name, class and level, the six attributes on a radar, and the stats they lead to. (compose d6285785)

use ely_nsh_base::{AvatarVariant, DescriptionListVariant, HeadingVariant, RadarChartVariant, Size, StackVariant, avatar, description_list, heading, radar_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CharacterSheet`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CharacterSheetProps {
    /// The character.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their portrait.
    #[prop(default)]
    pub portrait: Prop<SharedString>,
    /// Their class.
    #[prop(default)]
    pub job: Prop<SharedString>,
    /// Their level.
    #[prop(default)]
    pub level: Prop<u32>,
    /// The six attributes.
    #[prop(default)]
    pub attributes: Prop<Vec<f64>>,
    /// The derived stats' values.
    #[prop(default)]
    pub stats: Prop<Vec<SharedString>>,
    /// Filled or outlined radar.
    #[prop(default)]
    pub variant: Prop<CharacterSheetVariant>,
}

/// The looks of [`CharacterSheet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CharacterSheetVariant {
    /// A filled radar.
    #[default]
    Filled,
    /// An outlined radar.
    Outline,
}

/// a character at a glance: portrait, name, class and level, the six attributes on a radar, and the stats they lead to.
#[component]
pub fn CharacterSheet(props: CharacterSheetProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.name).src(props.portrait).variant(AvatarVariant::Square).size(Size::Large)
                        )
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Title)
                                .index(Prop::bind(move || SharedString::from(copy::CS_CLASS().replace("{class}", &props.job.get()).replace("{n}", &props.level.get().to_string()))))
                        )
                )
                .child(
                    radar_chart().label(copy::CS_ATTRIBUTES()).axes(split(copy::CS_AXES())).series(Prop::bind(move || vec![props.name.get()])).values(Prop::bind(move || vec![props.attributes.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { CharacterSheetVariant::Filled => RadarChartVariant::Filled, CharacterSheetVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    description_list().title(copy::CS_STATS()).terms(split(copy::CS_STAT_NAMES())).details(props.stats).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
