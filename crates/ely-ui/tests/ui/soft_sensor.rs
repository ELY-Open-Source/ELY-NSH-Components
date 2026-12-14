//! 2293 SoftSensor: generated from compose; renders and answers its checks.

use ely_nsh_industry::{soft_sensor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(soft_sensor().name("Melt index").value("12.4").unit("g/10 min").points(vec![vec![0.0, 12.1, 12.3]]).sampled("09:30"))))
}

#[test]
fn soft_sensor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/09:30/").unwrap(), "missing {}; on screen: {:?}", "text:/09:30/", app.screen().texts());
    assert!(app.screen().matches("label:/Melt index 12\\.4/").unwrap(), "missing {}; on screen: {:?}", "label:/Melt index 12\\.4/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SN_AXES".into(), "QV0S0 | QV0S1".into()), ("SN_FIT".into(), "QV1S0".into()), ("SN_LAB".into(), "QV2S0".into()), ("SN_SERIES".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(soft_sensor().name("Melt index").value("12.4").unit("g/10 min").points(vec![vec![0.0, 12.1, 12.3]]).sampled("09:30"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(soft_sensor().name("Melt index").value("12.4").unit("g/10 min").points(vec![vec![0.0, 12.1, 12.3]]).sampled("09:30"))))
}

#[test]
fn soft_sensor_overrides_copy() {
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
