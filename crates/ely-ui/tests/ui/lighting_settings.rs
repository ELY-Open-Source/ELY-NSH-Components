//! 1681 LightingSettings: generated from compose; renders and answers its checks.

use ely_nsh_car::{lighting_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lighting_settings().mode(2).on_extras(move |v: &Vec<String>| said.set(format!("extras {}", v.len()).into())))))
}

#[test]
fn lighting_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Auto high beam/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:extras 1").unwrap(), "missing {}; on screen: {:?}", "text:said:extras 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LI_EXTRAS".into(), "QV0S0".into()), ("LI_HEADLAMPS".into(), "QV1S0".into()), ("LI_HINTS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("LI_ITEMS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("LI_MODES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lighting_settings().mode(2).on_extras(move |v: &Vec<String>| said.set(format!("extras {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lighting_settings().mode(2).on_extras(move |v: &Vec<String>| said.set(format!("extras {}", v.len()).into())))))
}

#[test]
fn lighting_settings_overrides_copy() {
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
