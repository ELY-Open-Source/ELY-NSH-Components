//! 0923 MoodCheckIn: a daily mood check-in: how today feels on a scale, energy on a slider, what is behind it as chips, the past week's moods as a trace, and a key to save. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, NumberRange, Size, SliderVariant, SparklineVariant, StackVariant, SurveyQuestionVariant, button, chip_select, slider, sparkline, stack, survey_question};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MoodCheckIn`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MoodCheckInProps {
    /// The past week's moods, 1 to 5.
    #[prop(default)]
    pub week: Prop<Vec<f64>>,
    /// What may be behind the mood.
    #[prop(default)]
    pub factors: Prop<Vec<SharedString>>,
    /// Bar or stepped slider.
    #[prop(default)]
    pub variant: Prop<MoodCheckInVariant>,
}

/// The looks of [`MoodCheckIn`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MoodCheckInVariant {
    /// A bar slider.
    #[default]
    Bar,
    /// A stepped slider.
    Steps,
}

/// What a [`MoodCheckIn`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MoodCheckInEvent {
    /// The check-in was saved.
    #[args(mood, energy, factors)]
    Save(u32, f64, Vec<String>),
}

/// a daily mood check-in: how today feels on a scale, energy on a slider, what is behind it as chips, the past week's moods as a trace, and a key to save.
#[component]
pub fn MoodCheckIn(props: MoodCheckInProps, cx: Scope<MoodCheckInEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mood = signal(Vec::<u32>::new());
            let energy = signal(5.0f64);
            let why = signal(Vec::<String>::new());
            stack().variant(StackVariant::Column)
                .child(
                    survey_question().question(copy::MD_QUESTION()).options(split(copy::MD_ANCHORS())).value(Prop::bind(move || mood.get())).on_change(move |v: &Vec<u32>| mood.set(v.clone())).variant(SurveyQuestionVariant::Scale)
                )
                .child(
                    slider().label(copy::MD_ENERGY()).value(Prop::bind(move || vec![energy.get()])).range(NumberRange::new(0.0, 10.0, 1.0)).format(copy::MD_ENERGY_FMT()).on_change(move |v: &Vec<f64>| energy.set(v.first().copied().unwrap_or(0.0)))
                        .variant(Prop::bind(move || match props.variant.get() { MoodCheckInVariant::Bar => SliderVariant::Bar, MoodCheckInVariant::Steps => SliderVariant::Steps }))
                )
                .child(
                    chip_select().label(copy::MD_WHY()).items(props.factors).value(Prop::bind(move || why.with(|w| w.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| why.set(v.clone())).size(Size::Small)
                )
                .child(
                    sparkline().label(copy::MD_WEEK()).values(props.week).variant(SparklineVariant::Bars)
                )
                .child(
                    button().label(copy::MD_SAVE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || mood.with(|m| m.is_empty())))
                        .on_press(move || cx.emit(MoodCheckInEvent::Save(mood.with(|m| m.first().copied().unwrap_or(0)), energy.get(), why.get())))
                )
        })
    })
}
