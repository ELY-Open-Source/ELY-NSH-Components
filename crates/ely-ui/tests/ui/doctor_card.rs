//! 0836 DoctorCard: generated from compose; renders and answers its checks.

use ely_nsh_medical::{doctor_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(doctor_card().name("Dr. Eva Lund").specialty("Cardiology").values(vec!["4.8".into()]).score(5).on_book(move || said.set("book".into()))))
}

#[test]
fn doctor_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Cardiology").unwrap(), "missing {}; on screen: {:?}", "text:Cardiology", app.screen().texts());
    app.press("text:BOOK VISIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book").unwrap(), "missing {}; on screen: {:?}", "text:said:book", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DC_BOOK".into(), "QV0S0".into()), ("DC_FORMAT".into(), "QV1S0 {n} {total}".into()), ("DC_SCORE".into(), "QV2S0".into()), ("DC_STATS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("DC_STEP".into(), "QV4S0 {n} {total}".into()), ("DC_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(doctor_card().name("Dr. Eva Lund").specialty("Cardiology").values(vec!["4.8".into()]).score(5).on_book(move || said.set("book".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(doctor_card().name("Dr. Eva Lund").specialty("Cardiology").values(vec!["4.8".into()]).score(5).on_book(move || said.set("book".into()))))
}

#[test]
fn doctor_card_overrides_copy() {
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
