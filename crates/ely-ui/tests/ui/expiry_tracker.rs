//! 0745 ExpiryTracker: generated from compose; renders and answers its checks.

use ely_logistics::{expiry_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(expiry_tracker().weeks(vec!["W1".into()]).units(vec![12.0]).lots(vec!["LOT 2611".into(), "LOT 2702".into()]).dates(vec!["DEC 14".into(), "MAR 3".into()]).within(vec![1, 10])))
}

#[test]
fn expiry_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LOT 2611").unwrap(), "missing {}; on screen: {:?}", "text:LOT 2611", app.screen().texts());
    assert!(!app.screen().matches("text:LOT 2702").unwrap(), "still shows {}; on screen: {:?}", "text:LOT 2702", app.screen().texts());
    app.press("text:12 WEEKS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:LOT 2702").unwrap(), "missing {}; on screen: {:?}", "text:LOT 2702", app.screen().texts());
}
