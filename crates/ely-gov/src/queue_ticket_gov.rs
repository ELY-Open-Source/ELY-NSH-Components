//! 2420 QueueTicketGov: a queue ticket: the number in big digits, how many are ahead, the wait and the window, a lamp when called, and a key to leave the queue. (compose 13cd6e1b)

use ely_nsh_base::{CounterVariant, DescriptionListVariant, LedIndicatorVariant, PanelVariant, SegmentDisplayVariant, Size, StackVariant, counter, description_list, inline_confirm, led_indicator, panel, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QueueTicketGov`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QueueTicketGovProps {
    /// The ticket number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// How many are ahead.
    #[prop(default)]
    pub ahead: Prop<u32>,
    /// The expected wait.
    #[prop(default)]
    pub wait: Prop<SharedString>,
    /// The window to go to.
    #[prop(default)]
    pub window: Prop<SharedString>,
    /// The number was called.
    #[prop(default)]
    pub called: Prop<bool>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<QueueTicketGovVariant>,
}

/// The looks of [`QueueTicketGov`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QueueTicketGovVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// What a [`QueueTicketGov`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QueueTicketGovEvent {
    /// Leave was confirmed.
    Leave,
}

/// a queue ticket: the number in big digits, how many are ahead, the wait and the window, a lamp when called, and a key to leave the queue.
#[component]
pub fn QueueTicketGov(props: QueueTicketGovProps, cx: Scope<QueueTicketGovEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::QT_TITLE()).meta(copy::QT_META()).variant(PanelVariant::Inset)
                .child(
                    segment_display().label(copy::QT_NUMBER()).value(props.number).places(4).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { QueueTicketGovVariant::Led => SegmentDisplayVariant::Led, QueueTicketGovVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            counter().label(copy::QT_AHEAD()).value(props.ahead).places(3).variant(CounterVariant::Cells)
                        )
                        .child(
                            description_list().title(copy::QT_WHERE()).terms(split(copy::QT_TERMS())).details(Prop::bind(move || vec![props.wait.get(), props.window.get()])).variant(DescriptionListVariant::Cells)
                        )
                )
                .child(
                    led_indicator().label(copy::QT_CALLED()).lit(props.called).on(copy::QT_GO()).off(copy::QT_WAITING()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    inline_confirm().action(copy::QT_LEAVE()).prompt(copy::QT_LEAVE_ASK()).confirm(copy::QT_YES()).cancel(copy::QT_NO()).done(copy::QT_LEFT())
                        .on_confirm(move || cx.emit(QueueTicketGovEvent::Leave))
                )
        })
    })
}
