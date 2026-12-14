//! 1038 WeeklyReport: a learner's week in review: the week's dates, study time, lessons, quizzes and streak each with the change from last week, the study minutes by day, a line on the week's best moment, and a key to share it. (compose 0ca0a536)

use ely_nsh_base::{BlockquoteVariant, ButtonVariant, HeadingVariant, Size, StackVariant, StatCardVariant, blockquote, button, heading, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WeeklyReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WeeklyReportProps {
    /// The week's dates.
    #[prop(default)]
    pub week: Prop<SharedString>,
    /// Study time, lessons, quizzes and streak.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Each one's change from last week.
    #[prop(default)]
    pub deltas: Prop<Vec<SharedString>>,
    /// Study minutes each day.
    #[prop(default)]
    pub minutes: Prop<Vec<f32>>,
    /// The week's best moment.
    #[prop(default)]
    pub best: Prop<SharedString>,
    /// Plate or ink cards.
    #[prop(default)]
    pub variant: Prop<WeeklyReportVariant>,
}

/// The looks of [`WeeklyReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WeeklyReportVariant {
    /// Plates.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// What a [`WeeklyReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WeeklyReportEvent {
    /// Sharing was asked for.
    Share,
}

/// a learner's week in review: the week's dates, study time, lessons, quizzes and streak each with the change from last week, the study minutes by day, a line on the week's best moment, and a key to share it.
#[component]
pub fn WeeklyReport(props: WeeklyReportProps, cx: Scope<WeeklyReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let names = ely_nsh_base::copy::parts(copy::WR_ITEMS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            let cards = dynamic(move || {
                let look = match props.variant.get() { WeeklyReportVariant::Plate => StatCardVariant::Plate, WeeklyReportVariant::Ink => StatCardVariant::Ink };
                let (values, deltas, minutes) = (props.values.get(), props.deltas.get(), props.minutes.get());
                stack().variant(StackVariant::Grid).columns(2)
                    .children(names.clone().into_iter().enumerate().map(move |(i, n)| stat_card().label(n).value(values.get(i).cloned().unwrap_or_default()).delta(deltas.get(i).cloned().unwrap_or_default())
                        .up(copy::WR_UP()).down(copy::WR_DOWN()).period(copy::WR_PERIOD()).trend(if i == 0 { minutes.clone() } else { Vec::new() }).variant(look)))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.week).index(copy::WR_INDEX()).variant(HeadingVariant::Section)
                )
                .child(
                    cards
                )
                .child(
                    blockquote().text(props.best).cite(copy::WR_BEST()).variant(BlockquoteVariant::Rail)
                )
                .child(
                    button().label(copy::WR_SHARE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(WeeklyReportEvent::Share))
                )
        })
    })
}
