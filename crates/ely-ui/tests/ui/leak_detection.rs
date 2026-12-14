//! 2402 LeakDetection: generated from compose; renders and answers its checks.

use ely_nsh_energy::{leak_detection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(leak_detection().site(vec!["KP 118.4".into()]).on_patrol(move || said.set("patrol".into())))))
}

#[test]
fn leak_detection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:KP 118.4").unwrap(), "missing {}; on screen: {:?}", "text:KP 118.4", app.screen().texts());
    app.press("text:DISPATCH PATROL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:patrol").unwrap(), "missing {}; on screen: {:?}", "text:said:patrol", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LD_BALANCE".into(), "QV0S0".into()), ("LD_BODY".into(), "QV1S0".into()), ("LD_DISMISS".into(), "QV2S0".into()), ("LD_PATROL".into(), "QV3S0".into()), ("LD_PERCENT".into(), "QV4S0".into()), ("LD_SERIES".into(), "QV5S0".into()), ("LD_SITE".into(), "QV6S0".into()), ("LD_TERMS".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("LD_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(leak_detection().site(vec!["KP 118.4".into()]).on_patrol(move || said.set("patrol".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(leak_detection().site(vec!["KP 118.4".into()]).on_patrol(move || said.set("patrol".into())))))
}

#[test]
fn leak_detection_overrides_copy() {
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
