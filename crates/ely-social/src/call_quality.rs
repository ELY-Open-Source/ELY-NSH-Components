//! 1931 CallQuality: how well a call is carried: signal bars with a verdict, and on request the round trip, packet loss and bitrate. (compose 514165b9)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CaptionVariant, DescriptionListVariant, SignalBarsVariant, Size, StackVariant, badge, button, caption, description_list, signal_bars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CallQuality`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CallQualityProps {
    /// Signal bars lit, 0 to 4.
    #[prop(default)]
    pub bars: Prop<u32>,
    /// Round trip, packet loss and bitrate, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Signal or ink bars.
    #[prop(default)]
    pub variant: Prop<CallQualityVariant>,
}

/// The looks of [`CallQuality`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CallQualityVariant {
    /// Signal bars.
    #[default]
    Signal,
    /// Ink bars.
    Ink,
}

/// What a [`CallQuality`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CallQualityEvent {
    /// The figures were shown or hidden.
    #[args(open)]
    Details(bool),
}

/// how well a call is carried: signal bars with a verdict, and on request the round trip, packet loss and bitrate.
#[component]
pub fn CallQuality(props: CallQualityProps, cx: Scope<CallQualityEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let open = signal(false);
            let figures = dynamic(move || if open.get() { description_list().title(copy::CQ_FIGURES()).terms(split(copy::CQ_TERMS())).details(props.figures.get()).variant(DescriptionListVariant::Cells).into_element() } else { caption().text(copy::CQ_HIDDEN()).variant(CaptionVariant::Note).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            signal_bars().label(copy::CQ_LABEL()).value(props.bars).total(4u32).labels(split(copy::CQ_WORDS()))
                                .variant(Prop::bind(move || match props.variant.get() { CallQualityVariant::Signal => SignalBarsVariant::Signal, CallQualityVariant::Ink => SignalBarsVariant::Ink }))
                        )
                        .child(
                            badge().size(Size::Small).variant(BadgeVariant::Outline).label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::CQ_VERDICTS()).into_iter().nth(match props.bars.get() { 0..=1 => 0, 2 => 1, _ => 2 }).unwrap_or_default())))
                        )
                )
                .child(
                    button().variant(ButtonVariant::Link).size(Size::Small)
                        .label(Prop::bind(move || SharedString::from(if open.get() { copy::CQ_HIDE() } else { copy::CQ_SHOW() })))
                        .on_press(move || { open.update(|o| *o = !*o); cx.emit(CallQualityEvent::Details(open.get_untracked())) })
                )
                .child(
                    figures
                )
        })
    })
}
