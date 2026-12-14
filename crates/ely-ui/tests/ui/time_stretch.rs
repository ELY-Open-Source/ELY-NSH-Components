//! 1340 TimeStretch: generated from compose; renders and answers its checks.

use ely_nsh_audio::{time_stretch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(time_stretch().tempo(120.0).ratio(2.0).methods(vec!["Beats".into(), "Tonal".into()]))))
}

#[test]
fn time_stretch_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:60.0").unwrap(), "missing {}; on screen: {:?}", "text:60.0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TS_FROM".into(), "QV0S0".into()), ("TS_METHOD".into(), "QV1S0".into()), ("TS_RATIO".into(), "QV2S0".into()), ("TS_TO".into(), "QV3S0".into()), ("TS_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(time_stretch().tempo(120.0).ratio(2.0).methods(vec!["Beats".into(), "Tonal".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(time_stretch().tempo(120.0).ratio(2.0).methods(vec!["Beats".into(), "Tonal".into()]))))
}

#[test]
fn time_stretch_overrides_copy() {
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
