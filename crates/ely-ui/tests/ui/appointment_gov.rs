//! 2419 AppointmentGov: generated from compose; renders and answers its checks.

use ely_nsh_gov::{appointment_gov};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(appointment_gov().offices(vec!["Civic Center".into()]).slots(vec!["09:00".into(), "09:30".into()]).day("2026-12-09"))))
}

#[test]
fn appointment_gov_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^09:30$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^09:30$/i", app.screen().texts());
    assert!(app.screen().matches("text:SERVICE OFFICE").unwrap(), "missing {}; on screen: {:?}", "text:SERVICE OFFICE", app.screen().texts());
    assert!(app.screen().matches("text:BOOK APPOINTMENT").unwrap(), "missing {}; on screen: {:?}", "text:BOOK APPOINTMENT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AP_BOOK".into(), "QV0S0".into()), ("AP_DAY".into(), "QV1S0".into()), ("AP_MONTHS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8 | QV2S9 | QV2S10 | QV2S11".into()), ("AP_MONTH_KEYS".into(), "QV3S0 | QV3S1".into()), ("AP_OFFICE".into(), "QV4S0".into()), ("AP_PICK".into(), "QV5S0".into()), ("AP_TIMES".into(), "QV6S0".into()), ("AP_WEEKDAYS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 | QV7S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(appointment_gov().offices(vec!["Civic Center".into()]).slots(vec!["09:00".into(), "09:30".into()]).day("2026-12-09"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(appointment_gov().offices(vec!["Civic Center".into()]).slots(vec!["09:00".into(), "09:30".into()]).day("2026-12-09"))))
}

#[test]
fn appointment_gov_overrides_copy() {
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
