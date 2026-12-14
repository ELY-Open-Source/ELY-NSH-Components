//! 0868 PainScaleInput: a pain score from 0 to 10 on stepped slider, the words for that band under it, where it hurts picked as chips, and a key to record it. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, NumberRange, PanelVariant, Size, SliderVariant, TextVariant, button, chip_select, panel, slider, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PainScaleInput`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PainScaleInputProps {
    /// Where it can hurt.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Steps or a bar.
    #[prop(default)]
    pub variant: Prop<PainScaleInputVariant>,
    /// The slider's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PainScaleInput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PainScaleInputVariant {
    /// Steps.
    #[default]
    Steps,
    /// A bar.
    Bar,
}

/// What a [`PainScaleInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PainScaleInputEvent {
    /// The score was recorded.
    #[args(score, places)]
    Record(u32, Vec<String>),
}

/// a pain score from 0 to 10 on stepped slider, the words for that band under it, where it hurts picked as chips, and a key to record it.
#[component]
pub fn PainScaleInput(props: PainScaleInputProps, cx: Scope<PainScaleInputEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let score = signal(0.0f64);
            let places = signal(Vec::<String>::new());
            let band = move || split(copy::PS_BANDS())[match score.get() as u32 { 0 => 0, 1..=3 => 1, 4..=6 => 2, 7..=9 => 3, _ => 4 }].clone();
            panel().title(copy::PS_TITLE()).variant(PanelVariant::Inset)
                .child(
                    slider().label(copy::PS_SCORE()).value(Prop::bind(move || vec![score.get()])).range(NumberRange::new(0.0, 10.0, 1.0)).format(copy::PS_FORMAT()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { PainScaleInputVariant::Steps => SliderVariant::Steps, PainScaleInputVariant::Bar => SliderVariant::Bar }))
                        .on_change(move |v: &Vec<f64>| score.set(v.first().copied().unwrap_or(0.0)))
                )
                .child(
                    text().text(Prop::bind(band)).variant(TextVariant::Card)
                )
                .child(
                    chip_select().label(copy::PS_WHERE()).items(props.places).value(Prop::bind(move || places.with(|p| p.iter().map(|x| SharedString::from(x.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| places.set(v.clone())).size(Size::Small)
                )
                .child(
                    button().label(copy::PS_RECORD()).variant(ButtonVariant::Primary).on_press(move || cx.emit(PainScaleInputEvent::Record(score.get() as u32, places.get())))
                )
        })
    })
}
