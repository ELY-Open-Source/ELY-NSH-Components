//! Schedule model of WeekView, DayView and AgendaView: events read from ISO times, laid into day columns and side-by-side lanes, grouped by day.

use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use nsh_core::prelude::*;

/// One event, as the app passes it.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ScheduleEvent {
    /// Who it is, unique among the events.
    pub id: SharedString,
    /// What it is called.
    pub title: SharedString,
    /// When it starts, ISO local time (`"2026-12-07T09:00"`).
    pub start: SharedString,
    /// When it ends, ISO local time, after `start` on the same day.
    pub end: SharedString,
}

/// An event that read: its times.
#[derive(Debug, Clone, PartialEq)]
pub struct Timed {
    /// The event.
    pub event: ScheduleEvent,
    /// Its start.
    pub start: NaiveDateTime,
    /// Its end.
    pub end: NaiveDateTime,
}

/// An event drawn in a day column: its box in points and its lane among `lanes` side by side.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    /// The event and its times.
    pub timed: Timed,
    /// Its day column, from the first day shown.
    pub day: usize,
    /// Its lane, from the left.
    pub lane: usize,
    /// The lanes its overlapping group shares.
    pub lanes: usize,
    /// Its top in points from the scale's start.
    pub top: f32,
    /// Its drawn height in points.
    pub height: f32,
}

/// The scale a day column draws: from and to in seconds of the day, points per hour, and the least height of a block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    pub from: u32,
    pub to: u32,
    pub hour: f32,
    pub least: f32,
}

impl Scale {
    /// The column's height in points.
    pub fn height(&self) -> f32 {
        (self.to - self.from) as f32 / 3600.0 * self.hour
    }

    /// An event's box: top and height, at least `least` tall and inside the column; none when no second of it is on the scale.
    pub fn span(&self, t: &Timed) -> Option<(f32, f32)> {
        let start = seconds(t.start, t.start).max(self.from);
        let end = seconds(t.start, t.end).min(self.to);
        (end > start).then(|| {
            let height = ((end - start) as f32 / 3600.0 * self.hour)
                .max(self.least)
                .min(self.height());
            let top = ((start - self.from) as f32 / 3600.0 * self.hour).min(self.height() - height);
            (top, height)
        })
    }
}

/// A time as the schedule shows and speaks it: `HH:MM`, with seconds when it has them.
pub fn clock(at: NaiveDateTime) -> String {
    if at.second() == 0 {
        at.format("%H:%M").to_string()
    } else {
        at.format("%H:%M:%S").to_string()
    }
}

/// An ISO local time, with or without seconds.
pub fn parse(text: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M")
        .or_else(|_| NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S"))
        .ok()
}

/// The events whose times read and run forward within one day; each other one is an error naming it.
pub fn read(events: &[ScheduleEvent]) -> (Vec<Timed>, Vec<SharedString>) {
    let mut good = Vec::new();
    let mut bad = Vec::new();
    for event in events {
        match (parse(&event.start), parse(&event.end)) {
            (Some(start), Some(end))
                if end > start && (end.date() == start.date() || end == midnight_after(start)) =>
            {
                good.push(Timed {
                    event: event.clone(),
                    start,
                    end,
                });
            }
            _ => bad.push(event.id.clone()),
        }
    }
    good.sort_by_key(|t| (t.start, t.end));
    (good, bad)
}

/// The midnight that ends `at`'s day.
fn midnight_after(at: NaiveDateTime) -> NaiveDateTime {
    (at.date() + Duration::days(1)).and_time(NaiveTime::MIN)
}

/// The seconds from midnight of a time; an end at the next midnight is 86400.
pub fn seconds(start: NaiveDateTime, at: NaiveDateTime) -> u32 {
    if at.date() > start.date() {
        return 24 * 3600;
    }
    at.num_seconds_from_midnight()
}

/// The events of the `days` from `first` drawn on `scale`, each in its column; boxes that overlap as drawn sit side by side. Events with no second on the scale come back by id.
pub fn place(
    timed: &[Timed],
    first: NaiveDate,
    days: usize,
    scale: Scale,
) -> (Vec<Placed>, Vec<SharedString>) {
    let mut placed = Vec::new();
    let mut outside = Vec::new();
    for day in 0..days {
        let date = first + Duration::days(day as i64);
        let mut boxes: Vec<(Timed, f32, f32)> = Vec::new();
        for t in timed.iter().filter(|t| t.start.date() == date) {
            match scale.span(t) {
                Some((top, height)) => boxes.push((t.clone(), top, height)),
                None => outside.push(t.event.id.clone()),
            }
        }
        boxes.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2).reverse()));
        let mut group: Vec<(Timed, f32, f32, usize)> = Vec::new();
        let mut group_end = f32::NEG_INFINITY;
        let mut lane_ends: Vec<f32> = Vec::new();
        let mut flush = |group: &mut Vec<(Timed, f32, f32, usize)>, lane_ends: &mut Vec<f32>| {
            let lanes = lane_ends.len().max(1);
            for (timed, top, height, lane) in group.drain(..) {
                placed.push(Placed {
                    timed,
                    day,
                    lane,
                    lanes,
                    top,
                    height,
                });
            }
            lane_ends.clear();
        };
        for (t, top, height) in boxes {
            if top >= group_end {
                flush(&mut group, &mut lane_ends);
            }
            let bottom = top + height;
            let lane = match lane_ends.iter().position(|&end| end <= top) {
                Some(free) => {
                    lane_ends[free] = bottom;
                    free
                }
                None => {
                    lane_ends.push(bottom);
                    lane_ends.len() - 1
                }
            };
            group_end = if group.is_empty() {
                bottom
            } else {
                group_end.max(bottom)
            };
            group.push((t, top, height, lane));
        }
        flush(&mut group, &mut lane_ends);
    }
    (placed, outside)
}

/// The most lanes any group of `day` uses.
pub fn lanes_of(placed: &[Placed], day: usize) -> usize {
    placed
        .iter()
        .filter(|p| p.day == day)
        .map(|p| p.lanes)
        .max()
        .unwrap_or(1)
}

/// The events by day, in order: each day with its events.
pub fn by_day(timed: &[Timed]) -> Vec<(NaiveDate, Vec<Timed>)> {
    let mut days: Vec<(NaiveDate, Vec<Timed>)> = Vec::new();
    for t in timed {
        match days.last_mut() {
            Some((date, list)) if *date == t.start.date() => list.push(t.clone()),
            _ => days.push((t.start.date(), vec![t.clone()])),
        }
    }
    days
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(id: &'static str, start: &'static str, end: &'static str) -> ScheduleEvent {
        ScheduleEvent {
            id: id.into(),
            title: id.into(),
            start: start.into(),
            end: end.into(),
        }
    }

    #[test]
    fn events_read_in_order_and_bad_times_are_named() {
        let (good, bad) = read(&[
            ev("b", "2026-12-07T10:00", "2026-12-07T11:00"),
            ev("a", "2026-12-07T09:00", "2026-12-07T09:30"),
            ev("late", "2026-12-07T23:00", "2026-12-08T00:00"),
            ev("back", "2026-12-07T10:00", "2026-12-07T09:00"),
            ev("over", "2026-12-07T23:00", "2026-12-08T01:00"),
            ev("text", "noon", "2026-12-07T13:00"),
        ]);
        let ids: Vec<_> = good.iter().map(|t| t.event.id.as_ref()).collect();
        assert_eq!(ids, ["a", "b", "late"]);
        assert_eq!(bad, ["back", "over", "text"]);
        assert_eq!(seconds(good[2].start, good[2].end), 86400);
    }

    const DESK: Scale = Scale {
        from: 8 * 3600,
        to: 20 * 3600,
        hour: 48.0,
        least: 24.0,
    };
    const PHONE: Scale = Scale {
        least: 46.0,
        ..DESK
    };

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 7).unwrap()
    }

    #[test]
    fn overlapping_events_share_lanes_and_later_ones_reuse_free_lanes() {
        let (good, _) = read(&[
            ev("a", "2026-12-07T09:00", "2026-12-07T11:00"),
            ev("b", "2026-12-07T09:30", "2026-12-07T10:00"),
            ev("c", "2026-12-07T10:00", "2026-12-07T10:30"),
            ev("d", "2026-12-07T12:00", "2026-12-07T13:00"),
            ev("e", "2026-12-09T08:00", "2026-12-09T09:00"),
        ]);
        let (placed, outside) = place(&good, day(), 7, DESK);
        let at = |id: &str| placed.iter().find(|p| p.timed.event.id == id).unwrap();
        assert_eq!((at("a").lane, at("a").lanes), (0, 2));
        assert_eq!((at("b").lane, at("b").lanes), (1, 2));
        assert_eq!((at("c").lane, at("c").lanes), (1, 2));
        assert_eq!((at("d").lane, at("d").lanes), (0, 1));
        assert_eq!(at("e").day, 2);
        assert!(outside.is_empty());
        assert_eq!(place(&good, day(), 1, DESK).0.len(), 4);
    }

    #[test]
    fn lanes_follow_the_drawn_boxes_not_the_times() {
        let (good, _) = read(&[
            ev("a", "2026-12-07T09:00", "2026-12-07T09:05"),
            ev("b", "2026-12-07T09:10", "2026-12-07T09:15"),
            ev("s", "2026-12-07T08:00:10", "2026-12-07T08:00:50"),
            ev("t", "2026-12-07T08:01:00", "2026-12-07T08:01:30"),
        ]);
        let (placed, _) = place(&good, day(), 1, DESK);
        let at = |id: &str| placed.iter().find(|p| p.timed.event.id == id).unwrap();
        assert_ne!(at("a").lane, at("b").lane);
        assert_ne!(at("s").lane, at("t").lane);
        for p in &placed {
            for q in &placed {
                let side = p.lane != q.lane || p.timed.event.id == q.timed.event.id;
                let apart = p.top + p.height <= q.top || q.top + q.height <= p.top;
                assert!(
                    side || apart,
                    "{} and {} overlap in one lane",
                    p.timed.event.id,
                    q.timed.event.id
                );
            }
        }
    }

    #[test]
    fn floored_blocks_stay_in_the_column_and_off_scale_events_are_named() {
        let (good, _) = read(&[
            ev("end", "2026-12-07T19:59", "2026-12-07T20:00"),
            ev("clip", "2026-12-07T07:00", "2026-12-07T08:01"),
            ev("off", "2026-12-07T21:00", "2026-12-07T22:00"),
        ]);
        let (placed, outside) = place(&good, day(), 1, PHONE);
        let at = |id: &str| placed.iter().find(|p| p.timed.event.id == id).unwrap();
        assert_eq!(at("end").top + at("end").height, PHONE.height());
        assert_eq!((at("clip").top, at("clip").height), (0.0, 46.0));
        assert_eq!(outside, ["off"]);
    }

    #[test]
    fn times_show_seconds_only_when_they_have_them() {
        let (good, _) = read(&[ev("s", "2026-12-07T08:00:10", "2026-12-07T08:01")]);
        assert_eq!(
            (clock(good[0].start), clock(good[0].end)),
            ("08:00:10".into(), "08:01".into())
        );
    }

    #[test]
    fn the_agenda_groups_by_day() {
        let (good, _) = read(&[
            ev("a", "2026-12-07T09:00", "2026-12-07T10:00"),
            ev("b", "2026-12-08T09:00", "2026-12-08T10:00"),
            ev("c", "2026-12-07T11:00", "2026-12-07T12:00"),
        ]);
        let days = by_day(&good);
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].1.len(), 2);
    }
}
