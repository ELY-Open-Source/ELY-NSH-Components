//! 0392 PositionCloseDialog: the fader sets the share, confirm reports the quantity.

use ely_base::button;
use ely_finance::position_close_dialog;
use nsh_core::prelude::*;

use nsh_testing::DragOptions;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let open = signal(false);
    let result = signal(String::from("none"));
    view()
        .child(button().label("open").on_press(move || open.set(true)))
        .child(text(move || format!("result:{}", result.get())))
        .child(
            position_close_dialog()
                .open(move || open.get())
                .symbol("AAPL")
                .qty(200.0)
                .on_close(move || {
                    open.set(false);
                    result.set("closed".into());
                })
                .on_confirm(move |qty: &f32| {
                    open.set(false);
                    result.set(format!("confirm {qty}"));
                }),
        )
}

fn opened() -> nsh_testing::Headless {
    let (mut app, _) = start::<Probe>();
    app.press("OPEN").unwrap();
    assert!(app.settle());
    app
}

#[test]
fn it_states_the_full_position_first() {
    let app = opened();
    for word in ["CLOSE POSITION", "Close 200 AAPL at market price.", "100%", "CONFIRM CLOSE"] {
        assert!(app.shows(word), "{word}: {:?}", app.screen().texts());
    }
}

#[test]
fn the_fader_sets_the_share_confirmed() {
    let mut app = opened();
    app.drag("label:CLOSE SIZE", point(px(0.0), px(68.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.shows("50%") && app.shows("Close 100 AAPL at market price."), "{:?}", app.screen().texts());
    app.press("CONFIRM CLOSE").unwrap();
    assert!(app.settle());
    assert!(app.shows("result:confirm 100"), "{:?}", app.screen().texts());
}

#[test]
fn cancel_closes() {
    let mut app = opened();
    app.press("CANCEL").unwrap();
    assert!(app.settle());
    assert!(app.shows("result:closed") && !app.shows("CONFIRM CLOSE"), "{:?}", app.screen().texts());
}
