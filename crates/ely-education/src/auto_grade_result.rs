//! 0984 AutoGradeResult: what the auto-marker found: the share of tests passed, each test with what it expected and got, the marker's log, and a key to run it again. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, DataTableVariant, LogViewerVariant, ProgressRingVariant, Size, StackVariant, button, data_table, log_viewer, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AutoGradeResult`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AutoGradeResultProps {
    /// Each test: name, expected, got, result.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// How many tests passed.
    #[prop(default)]
    pub passed: Prop<u32>,
    /// The marker's log, a line each.
    #[prop(default)]
    pub log: Prop<Vec<SharedString>>,
    /// Console or bare log.
    #[prop(default)]
    pub variant: Prop<AutoGradeResultVariant>,
}

/// The looks of [`AutoGradeResult`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AutoGradeResultVariant {
    /// A console.
    #[default]
    Console,
    /// Bare.
    Bare,
}

/// What a [`AutoGradeResult`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AutoGradeResultEvent {
    /// Running the tests again was asked for.
    Rerun,
}

/// what the auto-marker found: the share of tests passed, each test with what it expected and got, the marker's log, and a key to run it again.
#[component]
pub fn AutoGradeResult(props: AutoGradeResultProps, cx: Scope<AutoGradeResultEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let share = move || { let n = props.rows.with(|r| r.len()).max(1) as f64; props.passed.get() as f64 / n * 100.0 };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::AG_PASSED()).value(Prop::bind(share)).format(copy::AG_FORMAT()).variant(ProgressRingVariant::Ticks).size(Size::Small)
                        )
                        .child(
                            button().label(copy::AG_RERUN()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(AutoGradeResultEvent::Rerun))
                        )
                )
                .child(
                    data_table().label(copy::AG_LABEL()).columns(split(copy::AG_COLUMNS())).rows(props.rows).empty(copy::AG_EMPTY()).sort(copy::AG_SORT()).variant(DataTableVariant::Striped).size(Size::Small)
                )
                .child(
                    log_viewer().label(copy::AG_LOG()).lines(props.log).placeholder(copy::AG_NO_LOG()).levels(split(copy::AG_LEVELS())).follow(copy::AG_FOLLOW()).paused(copy::AG_PAUSED())
                        .variant(Prop::bind(move || match props.variant.get() { AutoGradeResultVariant::Console => LogViewerVariant::Console, AutoGradeResultVariant::Bare => LogViewerVariant::Bare }))
                )
        })
    })
}
