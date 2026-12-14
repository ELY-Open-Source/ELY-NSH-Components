//! 2600 HallucinationFlag: generated from compose; renders and answers its checks.

use ely_nsh_ai::{hallucination_flag};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hallucination_flag().text("The bridge opened in 1820.").claim("1820").evidence("It opened in 1883."))))
}

#[test]
fn hallucination_flag_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:It opened in 1883.").unwrap(), "missing {}; on screen: {:?}", "text:It opened in 1883.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HF_FLAG".into(), "QV0S0".into()), ("HF_KINDS".into(), "QV1S0".into()), ("HF_KIND_NAMES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("HF_SOURCES".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hallucination_flag().text("The bridge opened in 1820.").claim("1820").evidence("It opened in 1883."))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hallucination_flag().text("The bridge opened in 1820.").claim("1820").evidence("It opened in 1883."))))
}

#[test]
fn hallucination_flag_overrides_copy() {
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
