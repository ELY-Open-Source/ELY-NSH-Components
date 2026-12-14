//! 1394 RazorTool: the razor: a key to arm it with its shortcut, the count of cuts, and the clip's wave with the cut marks to move. (compose dd463052)

use ely_nsh_base::{SampleSlicerEvent, SampleSlicerVariant, Size, StackVariant, TextVariant, ToggleButtonVariant, kbd, sample_slicer, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RazorTool`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RazorToolProps {
    /// The clip's peaks, 0 to 1.
    #[prop(default)]
    pub peaks: Prop<Vec<f32>>,
    /// The cuts as shares of the clip, 0 to 1.
    #[prop(default)]
    pub cuts: Prop<Vec<f32>>,
    /// The clip length in seconds.
    #[prop(default)]
    pub duration: Prop<f32>,
    /// The razor is armed.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// Paper or ink lane.
    #[prop(default)]
    pub variant: Prop<RazorToolVariant>,
}

/// The looks of [`RazorTool`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RazorToolVariant {
    /// A paper lane.
    #[default]
    Paper,
    /// An ink lane.
    Ink,
}

/// What a [`RazorTool`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RazorToolEvent {
    /// The razor was armed or put away.
    #[args(on)]
    Arm(bool),
    /// A cut moved.
    #[args(cut, share)]
    Move(u32, f32),
}

/// the razor: a key to arm it with its shortcut, the count of cuts, and the clip's wave with the cut marks to move.
#[component]
pub fn RazorTool(props: RazorToolProps, cx: Scope<RazorToolEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let count = move || SharedString::from(copy::RZ_COUNT().replace("{n}", &props.cuts.with(|c| c.len()).to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toggle_button().label(copy::RZ_TOOL()).pressed(props.pressed).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(RazorToolEvent::Arm(*v)))
                        )
                        .child(
                            kbd().keys(split(copy::RZ_SHORTCUT())).action(copy::RZ_ACTION()).size(Size::Small)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(count))
                        )
                )
                .child(
                    sample_slicer().label(copy::RZ_LANE()).peaks(props.peaks).values(props.cuts).duration(props.duration).modes(split(copy::RZ_SNAPS())).labels(split(copy::RZ_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { RazorToolVariant::Paper => SampleSlicerVariant::Paper, RazorToolVariant::Ink => SampleSlicerVariant::Ink }))
                        .on_move(move |e: &SampleSlicerEvent| if let SampleSlicerEvent::Move(i, s) = e { cx.emit(RazorToolEvent::Move(*i, *s)) })
                )
        })
    })
}
