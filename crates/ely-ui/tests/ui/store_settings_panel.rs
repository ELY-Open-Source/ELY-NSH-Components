//! 0702 StoreSettingsPanel: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{store_settings_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_settings_panel().name("NORD").currencies(vec!["USD".into(), "EUR".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {} {}", v[0], v[1]).into()))))
}

#[test]
fn store_settings_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EUR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE SETTINGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save NORD EUR").unwrap(), "missing {}; on screen: {:?}", "text:said:save NORD EUR", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SE_COLLAPSE".into(), "QV0S0 {name}".into()), ("SE_CURRENCY".into(), "QV1S0".into()), ("SE_EMAILS".into(), "QV2S0".into()), ("SE_EMAIL_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("SE_EXPAND".into(), "QV4S0 {name}".into()), ("SE_NAME".into(), "QV5S0".into()), ("SE_NAME_HINT".into(), "QV6S0".into()), ("SE_OFF".into(), "QV7S0".into()), ("SE_ON".into(), "QV8S0".into()), ("SE_ONE".into(), "QV9S0".into()), ("SE_SAVE".into(), "QV10S0".into()), ("SE_SEND".into(), "QV11S0".into()), ("SE_STORE".into(), "QV12S0".into()), ("SE_TAX".into(), "QV13S0".into()), ("SE_TAX_HINT".into(), "QV14S0".into()), ("SE_TAX_IN".into(), "QV15S0".into()), ("SE_THREE".into(), "QV16S0".into()), ("SE_TITLE".into(), "QV17S0".into()), ("SE_TWO".into(), "QV18S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_settings_panel().name("NORD").currencies(vec!["USD".into(), "EUR".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {} {}", v[0], v[1]).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(store_settings_panel().name("NORD").currencies(vec!["USD".into(), "EUR".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {} {}", v[0], v[1]).into()))))
}

#[test]
fn store_settings_panel_overrides_copy() {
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
