//! 1719 OtaUpdate: generated from compose; renders and answers its checks.

use ely_nsh_car::{ota_update};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ota_update().details(vec!["2026.18".into()]).notes("Faster maps").downloaded(100.0))))
}

#[test]
fn ota_update_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/2026.18/").unwrap(), "missing {}; on screen: {:?}", "text:/2026.18/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OU_DOWNLOAD".into(), "QV0S0".into()), ("OU_INSTALL".into(), "QV1S0".into()), ("OU_LESS".into(), "QV2S0".into()), ("OU_MORE".into(), "QV3S0".into()), ("OU_PERCENT".into(), "QV4S0 {value}".into()), ("OU_RELEASE".into(), "QV5S0".into()), ("OU_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("OU_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ota_update().details(vec!["2026.18".into()]).notes("Faster maps").downloaded(100.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ota_update().details(vec!["2026.18".into()]).notes("Faster maps").downloaded(100.0))))
}

#[test]
fn ota_update_overrides_copy() {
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
