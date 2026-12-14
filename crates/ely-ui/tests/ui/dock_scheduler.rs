//! 0735 DockScheduler: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{dock_scheduler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dock_scheduler().start("2026-12-07").doors(vec!["D1".into()]).bookings(vec![vec!["0".into(), "09:00".into(), "10:00".into(), "NORDPOST".into(), "D1".into()]]).on_book(move || said.set("book".into()))))
}

#[test]
fn dock_scheduler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BOOK DOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book").unwrap(), "missing {}; on screen: {:?}", "text:said:book", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DS_BOOK".into(), "QV0S0".into()), ("DS_CHECKED".into(), "QV1S0 {item}".into()), ("DS_DOOR".into(), "QV2S0".into()), ("DS_LABEL".into(), "QV3S0".into()), ("DS_NOW".into(), "QV4S0".into()), ("DS_PICK".into(), "QV5S0".into()), ("DS_WEEKDAYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dock_scheduler().start("2026-12-07").doors(vec!["D1".into()]).bookings(vec![vec!["0".into(), "09:00".into(), "10:00".into(), "NORDPOST".into(), "D1".into()]]).on_book(move || said.set("book".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dock_scheduler().start("2026-12-07").doors(vec!["D1".into()]).bookings(vec![vec!["0".into(), "09:00".into(), "10:00".into(), "NORDPOST".into(), "D1".into()]]).on_book(move || said.set("book".into()))))
}

#[test]
fn dock_scheduler_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
