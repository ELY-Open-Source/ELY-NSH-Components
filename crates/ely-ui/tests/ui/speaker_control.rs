//! 1512 SpeakerControl: generated from compose; renders and answers its checks.

use ely_nsh_home::{speaker_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speaker_control().title("Morning Radio").duration(180.0).volume(40.0))))
}

#[test]
fn speaker_control_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/morning radio/i").unwrap(), "missing {}; on screen: {:?}", "text:/morning radio/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_LABEL".into(), "QV0S0".into()), ("SC_MUTE".into(), "QV1S0".into()), ("SC_UNMUTE".into(), "QV2S0".into()), ("SC_VOLUME".into(), "QV3S0".into()), ("SC_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speaker_control().title("Morning Radio").duration(180.0).volume(40.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speaker_control().title("Morning Radio").duration(180.0).volume(40.0))))
}

#[test]
fn speaker_control_overrides_copy() {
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
