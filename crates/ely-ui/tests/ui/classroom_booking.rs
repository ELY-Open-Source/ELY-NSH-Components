//! 1017 ClassroomBooking: generated from compose; renders and answers its checks.

use ely_nsh_education::{classroom_booking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(classroom_booking().rooms(vec!["Lab 2".into()]).taken(vec![0])))
}

#[test]
fn classroom_booking_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Booked").unwrap(), "missing {}; on screen: {:?}", "text:Booked", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CK_BOOK".into(), "QV0S0".into()), ("CK_CLEAR".into(), "QV1S0".into()), ("CK_CONTROLS".into(), "QV2S0 | QV2S1".into()), ("CK_DAY".into(), "QV3S0".into()), ("CK_KIT".into(), "QV4S0".into()), ("CK_KIT_ITEMS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("CK_MONTHS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9 | QV6S10 | QV6S11".into()), ("CK_PEOPLE".into(), "QV7S0".into()), ("CK_PERIOD".into(), "QV8S0".into()), ("CK_PERIODS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5".into()), ("CK_PICK".into(), "QV10S0".into()), ("CK_ROOM".into(), "QV11S0".into()), ("CK_TAKEN".into(), "QV12S0".into()), ("CK_WEEKDAYS".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3 | QV13S4 | QV13S5 | QV13S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(classroom_booking().rooms(vec!["Lab 2".into()]).taken(vec![0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(classroom_booking().rooms(vec!["Lab 2".into()]).taken(vec![0])))
}

#[test]
fn classroom_booking_overrides_copy() {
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
