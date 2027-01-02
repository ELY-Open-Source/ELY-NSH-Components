//! 0164 SideBar: a press on a row reports it.

use ely_nsh_base::{side_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(side_bar().label("side").sections(vec!["signal".into(), "system".into()]).items(vec!["mixer".into(), "clock".into(), "presets".into()]).members(vec![0, 0, 1]).on_navigate(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    // Its frame gives it no height: the rows make their own.
    for name in ["MIXER", "CLOCK", "PRESETS"] {
        assert!(app.shows(name), "{name}: {:?}", app.screen().texts());
    }
    app.press("label:presets").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:2"), "{:?}", app.screen().texts());
}

/// Forty rows in a frame of 400 points, over a footer.
#[component]
fn Tall() -> impl IntoElement {
    view().h(px(400.0)).child(side_bar().label("side").sections(vec!["signal".into()]).items((0..40).map(|i| format!("row {i}").into()).collect::<Vec<SharedString>>()).members(vec![0; 40]).footer("the foot"))
}

#[test]
fn a_frame_with_a_height_scrolls_its_rows_over_the_footer() {
    let (mut app, _) = start::<Tall>();
    let whole = |app: &nsh_testing::Headless, name: &str| !app.screen().layout(name).unwrap().expect(name).clipped;
    let foot = |app: &nsh_testing::Headless| app.screen().layout("text:THE FOOT").unwrap().expect("the foot").bounds;
    let at = foot(&app);
    assert!(at.origin.y + at.size.height <= app.screen().layout("label:side").unwrap().expect("the bar").bounds.origin.y + px(400.0), "{at:?}");
    assert!(whole(&app, "text:ROW 0") && !whole(&app, "text:ROW 39"), "forty rows do not fit");
    app.scroll("text:ROW 0", px(4000.0)).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(whole(&app, "text:ROW 39") && !whole(&app, "text:ROW 0"), "the last row is reached");
    assert_eq!(foot(&app), at, "the footer stays");
}
