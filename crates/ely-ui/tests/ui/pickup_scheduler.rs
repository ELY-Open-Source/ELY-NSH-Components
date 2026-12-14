//! 0717 PickupScheduler: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{PickupSchedulerEvent, pickup_scheduler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pickup_scheduler().windows(vec!["09-12".into(), "13-17".into()]).on_book(move |e: &PickupSchedulerEvent| { let PickupSchedulerEvent::Book(_, w, _) = e; said.set(format!("book {w}").into()) })))
}

#[test]
fn pickup_scheduler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:13-17").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SCHEDULE PICKUP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book 1").unwrap(), "missing {}; on screen: {:?}", "text:said:book 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PS_BOOK".into(), "QV0S0".into()), ("PS_DAY".into(), "QV1S0".into()), ("PS_KEYS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("PS_MONTHS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9 | QV3S10 | QV3S11".into()), ("PS_NOTE".into(), "QV4S0".into()), ("PS_NOTE_HINT".into(), "QV5S0".into()), ("PS_WEEKDAYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6".into()), ("PS_WINDOW".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pickup_scheduler().windows(vec!["09-12".into(), "13-17".into()]).on_book(move |e: &PickupSchedulerEvent| { let PickupSchedulerEvent::Book(_, w, _) = e; said.set(format!("book {w}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pickup_scheduler().windows(vec!["09-12".into(), "13-17".into()]).on_book(move |e: &PickupSchedulerEvent| { let PickupSchedulerEvent::Book(_, w, _) = e; said.set(format!("book {w}").into()) })))
}

#[test]
fn pickup_scheduler_overrides_copy() {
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
