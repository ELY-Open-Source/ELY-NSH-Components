//! 0145 PivotTable: totals add up by row and column, a header press sorts, a row press reports.

use ely_base::pivot_table;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let picked = signal(None::<u32>);
    view()
        .child(
            pivot_table()
                .label("hours")
                .row_field("bench")
                .column_field("week")
                .rows(vec!["b1".into(), "b2".into()])
                .columns(vec!["w1".into(), "w2".into()])
                .values(vec![vec![1.0, 2.0], vec![30.0, 4.0]])
                .total("total")
                .on_select(move |i: &u32| picked.set(Some(*i))),
        )
        .child(text(move || format!("picked:{:?}", picked.get())))
}

#[test]
fn totals_sum_and_presses_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("34") && app.shows("31") && app.shows("37"), "{:?}", app.screen().texts());
    app.press("label:w1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("W1 ▼"), "{:?}", app.screen().texts());
    app.press("label:b2").unwrap();
    assert!(app.settle());
    assert!(app.shows("picked:Some(1)"), "{:?}", app.screen().texts());
}
