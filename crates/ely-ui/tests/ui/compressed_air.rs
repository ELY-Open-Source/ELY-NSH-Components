//! 2281 CompressedAir: generated from compose; renders and answers its checks.

use ely_nsh_industry::{compressed_air};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressed_air().pressure(6.8).compressors(vec!["C-1".into(), "C-2".into()]).loads(vec![82.0, 0.0]).leak("14% of output"))))
}

#[test]
fn compressed_air_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:14% of output").unwrap(), "missing {}; on screen: {:?}", "text:14% of output", app.screen().texts());
    assert!(app.screen().matches("label:/C-1/").unwrap(), "missing {}; on screen: {:?}", "label:/C-1/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CX_DIAL".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CX_HEADER".into(), "QV1S0".into()), ("CX_IDLE".into(), "QV2S0".into()), ("CX_LEAK".into(), "QV3S0".into()), ("CX_LOAD".into(), "QV4S0 {value}".into()), ("CX_RUNNING".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressed_air().pressure(6.8).compressors(vec!["C-1".into(), "C-2".into()]).loads(vec![82.0, 0.0]).leak("14% of output"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressed_air().pressure(6.8).compressors(vec!["C-1".into(), "C-2".into()]).loads(vec![82.0, 0.0]).leak("14% of output"))))
}

#[test]
fn compressed_air_overrides_copy() {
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
