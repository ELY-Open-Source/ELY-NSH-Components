//! 1402 TimecodeDisplay: a big timecode readout with the frame rate to pick and a key to copy the timecode. (compose dd463052)

use ely_nsh_base::{CopyButtonVariant, SegmentDisplayVariant, Size, StackVariant, copy_button, dropdown_menu, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

const RATES: [u64; 5] = [24, 24, 25, 30, 30];

/// The props of [`TimecodeDisplay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TimecodeDisplayProps {
    /// The position in frames.
    #[prop(default)]
    pub frames: Prop<u32>,
    /// The frame rate chosen.
    #[prop(default)]
    pub rate: Prop<u32>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<TimecodeDisplayVariant>,
}

/// The looks of [`TimecodeDisplay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TimecodeDisplayVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// What a [`TimecodeDisplay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimecodeDisplayEvent {
    /// Another frame rate was chosen.
    #[args(rate)]
    Rate(u32),
}

/// a big timecode readout with the frame rate to pick and a key to copy the timecode.
#[component]
pub fn TimecodeDisplay(props: TimecodeDisplayProps, cx: Scope<TimecodeDisplayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rate = signal(props.rate.get_untracked());
            effect(move || rate.set(props.rate.get()));
            let code = move || { let r = RATES.get(rate.get() as usize).copied().unwrap_or(24); let f = props.frames.get() as u64; SharedString::from(format!("{:02}:{:02}:{:02}:{:02}", f / (r * 3600), f / (r * 60) % 60, f / r % 60, f % r)) };
            stack().variant(StackVariant::Row)
                .child(
                    segment_display().label(copy::TC_LABEL()).value(Prop::bind(code)).places(11)
                        .variant(Prop::bind(move || match props.variant.get() { TimecodeDisplayVariant::Led => SegmentDisplayVariant::Led, TimecodeDisplayVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            dropdown_menu().label(copy::TC_RATE()).trigger(copy::TC_PICK()).checked(copy::TC_CHECKED()).items(split(copy::TC_RATES())).value(Prop::bind(move || rate.get())).size(Size::Small)
                                .on_change(move |i: &u32| { rate.set(*i); cx.emit(TimecodeDisplayEvent::Rate(*i)) })
                        )
                        .child(
                            copy_button().value(Prop::bind(code)).label(copy::TC_COPY()).variant(CopyButtonVariant::Quiet).size(Size::Small)
                        )
                )
        })
    })
}
