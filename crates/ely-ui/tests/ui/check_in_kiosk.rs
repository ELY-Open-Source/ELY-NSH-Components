//! 0843 CheckInKiosk: generated from compose; renders and answers its checks.

use ely_nsh_medical::{check_in_kiosk};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(check_in_kiosk().src("asset:/gallery/assets/take2.png")))
}

#[test]
fn check_in_kiosk_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCAN CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Booking code scanner").unwrap(), "missing {}; on screen: {:?}", "label:Booking code scanner", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CK_CAMERA".into(), "QV0S0".into()), ("CK_CHECK_IN".into(), "QV1S0".into()), ("CK_CODE".into(), "QV2S0".into()), ("CK_CONTROLS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6".into()), ("CK_NAME".into(), "QV4S0".into()), ("CK_NAME_HINT".into(), "QV5S0".into()), ("CK_TITLE".into(), "QV6S0".into()), ("CK_WAY".into(), "QV7S0".into()), ("CK_WAYS".into(), "QV8S0 | QV8S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(check_in_kiosk().src("asset:/gallery/assets/take2.png")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(check_in_kiosk().src("asset:/gallery/assets/take2.png")))
}

#[test]
fn check_in_kiosk_overrides_copy() {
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
