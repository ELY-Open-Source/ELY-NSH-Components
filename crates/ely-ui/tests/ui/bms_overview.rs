//! 2337 BmsOverview: generated from compose; renders and answers its checks.

use ely_nsh_energy::{bms_overview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bms_overview().soc(0.62).readings(vec!["812 V".into()]).warnings(vec!["Rack 4 cell delta high".into()]))))
}

#[test]
fn bms_overview_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:812 V").unwrap(), "missing {}; on screen: {:?}", "text:812 V", app.screen().texts());
    assert!(app.screen().matches("text:/^Rack 4 cell delta high$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Rack 4 cell delta high$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BO_GAUGE".into(), "QV0S0 | QV0S1 | QV0S2 {value}".into()), ("BO_ITEMS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("BO_META".into(), "QV2S0".into()), ("BO_NONE".into(), "QV3S0".into()), ("BO_READINGS".into(), "QV4S0".into()), ("BO_SOC".into(), "QV5S0".into()), ("BO_TITLE".into(), "QV6S0".into()), ("BO_WARNINGS".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bms_overview().soc(0.62).readings(vec!["812 V".into()]).warnings(vec!["Rack 4 cell delta high".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bms_overview().soc(0.62).readings(vec!["812 V".into()]).warnings(vec!["Rack 4 cell delta high".into()]))))
}

#[test]
fn bms_overview_overrides_copy() {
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
