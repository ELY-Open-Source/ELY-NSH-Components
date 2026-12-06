//! GanttChart: tasks down the side, days across the top, each task a 1pt-outlined bar over its days; today a 1pt accent rule.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    scroll_area::{ScrollAreaVariant, scroll_area},
    tokens::{LINE, RADIUS, SPACE, Size, TEXT_CAPTION},
    typography::{body, label, value},
};
use crate::copy;

/// One task of a [`GanttChart`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct GanttTask {
    /// What the task is.
    pub name: SharedString,
    /// Its first day, from 1.
    pub start: u32,
    /// Its last day, from 1; at least `start`.
    pub end: u32,
}

/// The props of [`GanttChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GanttChartProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The tasks, top to bottom.
    #[prop(default)]
    pub tasks: Prop<Vec<GanttTask>>,
    /// Days shown; 0 shows up to the last task's end.
    #[prop(default)]
    pub days: Prop<u32>,
    /// The day marked as today, from 1; 0 marks none.
    #[prop(default)]
    pub today: Prop<u32>,
    /// Small, default or large rows and days.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The height of the day numbers over the lanes.
const HEAD_PT: Points = px(32.0);

/// Row height and day width per step.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (32.0, 24.0),
        Size::Default => (40.0, 32.0),
        Size::Large => (48.0, 40.0),
    }
}

/// Geist Mono's advance, in ems: every glyph is 600 of 1000 units wide.
const MONO_ADVANCE: f32 = 0.6;

/// The most days a chart draws; one number heads each day.
pub const MAX_DAYS: u32 = 1000;

/// The days the chart spans, or why it cannot be drawn: a task whose days start at 0, end before they start or pass the span, a today past the span, or more than [`MAX_DAYS`].
fn check(tasks: &[GanttTask], days: u32, today: u32) -> Result<u32, String> {
    let span = if days > 0 {
        days
    } else {
        tasks.iter().map(|t| t.end).max().unwrap_or(1).max(1)
    };
    if span > MAX_DAYS {
        return Err(copy::GANTT_TOO_LONG
            .replace("{days}", &span.to_string())
            .replace("{max}", &MAX_DAYS.to_string()));
    }
    if let Some(t) = tasks
        .iter()
        .find(|t| t.start == 0 || t.end < t.start || t.end > span)
    {
        return Err(copy::GANTT_INVALID
            .replace("{task}", &t.name)
            .replace("{start}", &t.start.to_string())
            .replace("{end}", &t.end.to_string())
            .replace("{days}", &span.to_string()));
    }
    if today > span {
        return Err(copy::GANTT_TODAY_INVALID
            .replace("{today}", &today.to_string())
            .replace("{days}", &span.to_string()));
    }
    Ok(span)
}

/// A task's offset and width in points.
fn bar(task: &GanttTask, day: f32) -> (f32, f32) {
    let start = task.start.max(1);
    (
        (start - 1) as f32 * day,
        (task.end.saturating_sub(start) + 1) as f32 * day,
    )
}

/// What a screen reader says for a task: the days its bar covers.
fn spoken(task: &GanttTask) -> SharedString {
    copy::GANTT_BAR
        .replace("{task}", &task.name)
        .replace("{start}", &task.start.to_string())
        .replace("{end}", &task.end.to_string())
        .into()
}

/// The tasks keyed by their place, so two tasks with one name stay two rows.
fn placed(tasks: &[GanttTask]) -> Vec<(usize, GanttTask)> {
    tasks.iter().cloned().enumerate().collect()
}

/// Names fixed at the start; the days scroll sideways under their numbers.
#[component]
pub fn GanttChart(props: GanttChartProps) -> impl IntoElement {
    let names_w = px(if is_desktop() { 160.0 } else { 96.0 });
    let metric = move || metrics(props.size.get());
    let checked = computed(move || {
        let out = props
            .tasks
            .with(|t| check(t, props.days.get(), props.today.get()));
        if let Err(e) = &out {
            log::error!("GanttChart: {e}");
        }
        out
    });
    let total = move || checked.with(|c| *c.as_ref().unwrap_or(&1));
    let width = move || px(total() as f32 * metric().1);
    let every = move || {
        let widest = copy::GANTT_DAY
            .replace("{n}", &total().to_string())
            .chars()
            .count() as f32;
        ((widest * MONO_ADVANCE * TEXT_CAPTION.0 + 8.0) / metric().1)
            .ceil()
            .max(1.0) as u32
    };
    let day_head = move |n: ReadSignal<u32>, _: ReadSignal<usize>| {
        view()
            .absolute()
            .top_0()
            .bottom_0()
            .left(move || px((n.get() - 1) as f32 * metric().1))
            .w(move || px(every() as f32 * metric().1))
            .flex_row()
            .items_center()
            .px(px(4.0))
            .child(
                value(move || {
                    SharedString::from(copy::GANTT_DAY.replace("{n}", &n.get().to_string()))
                })
                .text_size(TEXT_CAPTION)
                .number_of_lines(1u32),
            )
    };
    let names = view()
        .flex_col()
        .w(names_w)
        .flex_shrink_0()
        .pt(HEAD_PT)
        .child(each(
            move || props.tasks.with(|t| placed(t)),
            |t| t.0,
            move |task: ReadSignal<(usize, GanttTask)>, _: ReadSignal<usize>| {
                body(move || task.get().1.name)
                    .h(move || px(metric().0))
                    .number_of_lines(1u32)
                    .text_color(move || theme().foreground)
                    .accessibility_elements_hidden(true)
            },
        ));
    let lane = move |task: ReadSignal<(usize, GanttTask)>, _: ReadSignal<usize>| {
        let place = move || bar(&task.get().1, metric().1);
        view().h(move || px(metric().0)).w(width).child(
            view()
                .absolute()
                .top(px(8.0))
                .bottom(px(8.0))
                .left(move || px(place().0 + 2.0))
                .w(move || px(place().1 - 4.0))
                .rounded(RADIUS)
                .border(LINE)
                .border_color(move || theme().foreground)
                .bg(move || theme().muted)
                .role(AccessibilityRole::Text)
                .label(move || spoken(&task.get().1)),
        )
    };
    let today = when(
        move || (1..=total()).contains(&props.today.get()),
        move || {
            view()
                .absolute()
                .top(HEAD_PT)
                .bottom_0()
                .w(LINE)
                .left(move || px((props.today.get() as f32 - 0.5) * metric().1))
                .bg(move || theme().primary)
        },
    );
    let days = view().flex_1().min_w_0().child(
        scroll_area()
            .label(props.label)
            .variant(ScrollAreaVariant::Horizontal)
            .child(
                view()
                    .flex_col()
                    .w(width)
                    .child(
                        view()
                            .h(HEAD_PT)
                            .border_b(LINE)
                            .border_color(move || theme().border)
                            .accessibility_elements_hidden(true)
                            .child(each(
                                move || (1..=total()).step_by(every() as usize).collect::<Vec<_>>(),
                                |n| *n,
                                day_head,
                            )),
                    )
                    .child(each(move || props.tasks.with(|t| placed(t)), |t| t.0, lane))
                    .child(today),
            ),
    );
    let chart = view().flex_row().child(names).child(days);
    let problem = move || {
        body(move || SharedString::from(checked.with(|c| c.clone().err().unwrap_or_default())))
            .role(AccessibilityRole::Text)
            .text_color(move || theme().foreground)
    };
    view()
        .flex_col()
        .gap(SPACE)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(label(props.label))
        .child(when(
            move || checked.with(|c| c.is_ok()),
            move || chart.clone(),
        ))
        .child(when(move || checked.with(|c| c.is_err()), problem))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(start: u32, end: u32) -> GanttTask {
        GanttTask {
            name: "Mix".into(),
            start,
            end,
        }
    }

    #[test]
    fn bars_cover_their_days_inclusively() {
        assert_eq!(bar(&task(3, 5), 32.0), (64.0, 96.0));
        assert_eq!(spoken(&task(3, 5)), "Mix, day 3 to 5");
    }

    #[test]
    fn the_span_is_the_last_end_unless_set() {
        assert_eq!(check(&[task(1, 4), task(2, 9)], 0, 0), Ok(9));
        assert_eq!(check(&[task(1, 4)], 14, 14), Ok(14));
        assert_eq!(check(&[], 0, 0), Ok(1));
    }

    #[test]
    fn days_that_do_not_fit_are_errors_not_redrawn() {
        assert!(check(&[task(0, 3)], 0, 0).is_err());
        assert!(check(&[task(4, 2)], 0, 0).is_err());
        assert!(check(&[task(2, 9)], 5, 0).is_err());
        assert!(check(&[task(1, 3)], 0, 4).is_err());
        assert!(check(&[task(1, MAX_DAYS + 1)], 0, 0).is_err());
        assert!(check(&[], MAX_DAYS + 1, 0).is_err());
    }
}
