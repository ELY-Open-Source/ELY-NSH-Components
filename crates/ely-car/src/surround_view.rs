//! 1689 SurroundView: the cameras round the car: the view chosen from above, front, rear or the sides, and lamps for each side where something is close. (compose eaaaed5c)

use ely_nsh_base::{LedIndicatorVariant, Size, StackVariant, VideoFrameVariant, led_indicator, segmented_control, stack, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SurroundView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SurroundViewProps {
    /// The feed of the view shown.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The view: 0 top, 1 front, 2 rear, 3 sides.
    #[prop(default)]
    pub view: Prop<u32>,
    /// The sides with something close: 0 front, 1 rear, 2 left, 3 right.
    #[prop(default)]
    pub near: Prop<Vec<u32>>,
    /// A monitor or bare frame.
    #[prop(default)]
    pub variant: Prop<SurroundViewVariant>,
}

/// The looks of [`SurroundView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SurroundViewVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// Bare.
    Bare,
}

/// What a [`SurroundView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SurroundViewEvent {
    /// Another view was chosen.
    #[args(view)]
    View(u32),
}

/// the cameras round the car: the view chosen from above, front, rear or the sides, and lamps for each side where something is close.
#[component]
pub fn SurroundView(props: SurroundViewProps, cx: Scope<SurroundViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let sides = ely_nsh_base::copy::parts(copy::SV_SIDES()).into_iter().collect::<Vec<_>>();
            let lamp = move |i: u32| led_indicator().label(sides[i as usize].clone()).lit(Prop::bind(move || props.near.with(|n| n.contains(&i)))).on(copy::SV_CLOSE()).off(copy::SV_CLEAR()).variant(LedIndicatorVariant::Accent).size(Size::Small);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::SV_LABEL()).items(split(copy::SV_VIEWS())).value(props.view).size(Size::Small).on_change(move |i: &u32| cx.emit(SurroundViewEvent::View(*i)))
                )
                .child(
                    video_frame().src(props.src).title(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::SV_VIEWS()).into_iter().nth(props.view.get() as usize).unwrap_or_default()))).live(copy::SV_LIVE()).paused(copy::SV_PAUSED()).play(copy::SV_PLAY()).pause(copy::SV_PAUSE())
                        .variant(Prop::bind(move || match props.variant.get() { SurroundViewVariant::Monitor => VideoFrameVariant::Monitor, SurroundViewVariant::Bare => VideoFrameVariant::Bare }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            lamp(0)
                        )
                        .child(
                            lamp(1)
                        )
                        .child(
                            lamp(2)
                        )
                        .child(
                            lamp(3)
                        )
                )
        })
    })
}
