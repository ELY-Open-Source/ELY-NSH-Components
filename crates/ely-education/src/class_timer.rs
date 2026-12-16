//! 0961 ClassTimer: a timer for an activity: what it is for, the time left in large keycaps, keys for common lengths that start it, and a key to stop it early. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, CountdownVariant, HeadingVariant, Size, StackVariant, button, button_group, countdown, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClassTimer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClassTimerProps {
    /// What the time is for.
    #[prop(default)]
    pub activity: Prop<SharedString>,
    /// When it runs out, in milliseconds since the Unix epoch; 0 for not running.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// Keycaps or one line.
    #[prop(default)]
    pub variant: Prop<ClassTimerVariant>,
}

/// The looks of [`ClassTimer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClassTimerVariant {
    /// Keycaps.
    #[default]
    Segments,
    /// One line.
    Inline,
}

/// What a [`ClassTimer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClassTimerEvent {
    /// The timer was started.
    #[args(minutes)]
    Start(u32),
    /// The timer was stopped.
    Stop,
}

/// a timer for an activity: what it is for, the time left in large keycaps, keys for common lengths that start it, and a key to stop it early.
#[component]
pub fn ClassTimer(props: ClassTimerProps, cx: Scope<ClassTimerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let ends = signal(0.0f64);
            effect(move || ends.set(props.ends.get()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.activity).variant(HeadingVariant::Section)
                )
                .child(
                    countdown().label(copy::TM_LEFT()).target(Prop::bind(move || ends.get())).units(split(copy::TM_UNITS())).done(copy::TM_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { ClassTimerVariant::Segments => CountdownVariant::Segments, ClassTimerVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button_group().label(copy::TM_PRESETS()).items(split(copy::TM_LENGTHS())).size(Size::Small)
                                .on_press(move |i: &u32| { let m = [1u32, 3, 5, 10][(*i as usize).min(3)]; ends.set(nsh_core::time::unix_ms() + m as f64 * 60_000.0); cx.emit(ClassTimerEvent::Start(m)) })
                        )
                        .child(
                            button().label(copy::TM_STOP()).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || ends.get() == 0.0))
                                .on_press(move || { ends.set(0.0); cx.emit(ClassTimerEvent::Stop) })
                        )
                )
        })
    })
}
