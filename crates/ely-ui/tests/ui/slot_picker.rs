//! 0839 SlotPicker: generated from compose; renders and answers its checks.

use ely_nsh_medical::{SlotPickerEvent, slot_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(slot_picker().day("2026-12-09").slots(vec!["09:30".into(), "10:15".into()]).on_hold(move |e: &SlotPickerEvent| { if let SlotPickerEvent::Hold(d, t) = e { said.set(format!("hold {d} {t}").into()) } })))
}

#[test]
fn slot_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:10:15").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:HOLD SLOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hold 2026-12-09 10:15").unwrap(), "missing {}; on screen: {:?}", "text:said:hold 2026-12-09 10:15", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SL_CALENDAR".into(), "QV0S0".into()), ("SL_HOLD".into(), "QV1S0".into()), ("SL_MONTHS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8 | QV2S9 | QV2S10 | QV2S11".into()), ("SL_MONTH_KEYS".into(), "QV3S0 | QV3S1".into()), ("SL_NONE".into(), "QV4S0".into()), ("SL_PICKED".into(), "QV5S0".into()), ("SL_TIMES".into(), "QV6S0".into()), ("SL_WEEKDAYS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 | QV7S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(slot_picker().day("2026-12-09").slots(vec!["09:30".into(), "10:15".into()]).on_hold(move |e: &SlotPickerEvent| { if let SlotPickerEvent::Hold(d, t) = e { said.set(format!("hold {d} {t}").into()) } })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(slot_picker().day("2026-12-09").slots(vec!["09:30".into(), "10:15".into()]).on_hold(move |e: &SlotPickerEvent| { if let SlotPickerEvent::Hold(d, t) = e { said.set(format!("hold {d} {t}").into()) } })))
}

#[test]
fn slot_picker_overrides_copy() {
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
