//! 1483 StreamHealth: generated from compose; renders and answers its checks.

use ely_nsh_video::{stream_health};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stream_health().bars(4).figures(vec!["6000 kbps".into(), "60".into(), "0.1%".into(), "38 ms".into()]))))
}

#[test]
fn stream_health_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/6000 kbps/i").unwrap(), "missing {}; on screen: {:?}", "text:/6000 kbps/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HE_BAR_WORDS".into(), "QV0S0 | QV0S1 {bars} {total}".into()), ("HE_FIGURES".into(), "QV1S0".into()), ("HE_GOOD".into(), "QV2S0".into()), ("HE_HEALTH".into(), "QV3S0".into()), ("HE_LINK".into(), "QV4S0".into()), ("HE_NAMES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("HE_POOR".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stream_health().bars(4).figures(vec!["6000 kbps".into(), "60".into(), "0.1%".into(), "38 ms".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stream_health().bars(4).figures(vec!["6000 kbps".into(), "60".into(), "0.1%".into(), "38 ms".into()]))))
}

#[test]
fn stream_health_overrides_copy() {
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
