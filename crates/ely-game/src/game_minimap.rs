//! 2076 GameMinimap: the map around the player: allies, foes and goals as points on a grid, with keys to zoom in and out. (compose d6285785)

use ely_nsh_base::{CaptionVariant, IconButtonVariant, IconGlyph, ScatterChartVariant, Size, StackVariant, caption, icon_button, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GameMinimap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GameMinimapProps {
    /// Each mark: its kind (0 allies, 1 foes, 2 goals), x, y and size.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// The zoom step, 1 to 4.
    #[prop(default)]
    pub zoom: Prop<u32>,
    /// Points or bubbles.
    #[prop(default)]
    pub variant: Prop<GameMinimapVariant>,
}

/// The looks of [`GameMinimap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GameMinimapVariant {
    /// Points.
    #[default]
    Points,
    /// Bubbles sized by weight.
    Bubbles,
}

/// What a [`GameMinimap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GameMinimapEvent {
    /// The zoom changed.
    #[args(step)]
    Zoom(u32),
}

/// the map around the player: allies, foes and goals as points on a grid, with keys to zoom in and out.
#[component]
pub fn GameMinimap(props: GameMinimapProps, cx: Scope<GameMinimapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let zoom = signal(props.zoom.get_untracked().clamp(1, 4));
            effect(move || zoom.set(props.zoom.get().clamp(1, 4)));
            let step = move |d: i32| { zoom.set((zoom.get_untracked() as i32 + d).clamp(1, 4) as u32); cx.emit(GameMinimapEvent::Zoom(zoom.get_untracked())) };
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::MM_LABEL()).series(split(copy::MM_KINDS())).points(props.points).units(split(copy::MM_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { GameMinimapVariant::Points => ScatterChartVariant::Scatter, GameMinimapVariant::Bubbles => ScatterChartVariant::Bubble }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon_button().glyph(IconGlyph::Minus).label(copy::MM_OUT()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || step(-1))
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::MM_ZOOM().replace("{n}", &zoom.get().to_string())))).variant(CaptionVariant::Note)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Plus).label(copy::MM_IN()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || step(1))
                        )
                )
        })
    })
}
