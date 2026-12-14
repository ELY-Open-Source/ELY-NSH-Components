//! 1336 SampleEditor: generated from compose; renders and answers its checks.

use ely_nsh_audio::{sample_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_editor().name("Snare 04").peaks(vec![0.9, 0.4, 0.1]).duration(1.5))))
}

#[test]
fn sample_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1.50 s").unwrap(), "missing {}; on screen: {:?}", "text:1.50 s", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SM_GROUPS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SM_MORE".into(), "QV1S0".into()), ("SM_SELECTION".into(), "QV2S0".into()), ("SM_TERMS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("SM_TOOLS".into(), "QV4S0".into()), ("SM_TOOL_NAMES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4".into()), ("SM_WORDS".into(), "QV6S0 {time} | QV6S1 {start} {end} | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_editor().name("Snare 04").peaks(vec![0.9, 0.4, 0.1]).duration(1.5))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_editor().name("Snare 04").peaks(vec![0.9, 0.4, 0.1]).duration(1.5))))
}

#[test]
fn sample_editor_overrides_copy() {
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
