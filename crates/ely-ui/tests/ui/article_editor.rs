//! 2053 ArticleEditor: generated from compose; renders and answers its checks.

use ely_nsh_media::{article_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(article_editor().headline("Flood").on_submit(move |h: &String| said.set(format!("send {h}").into())))))
}

#[test]
fn article_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEND TO EDIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send Flood").unwrap(), "missing {}; on screen: {:?}", "text:said:send Flood", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AE_ADD_TAG".into(), "QV0S0".into()), ("AE_BODY".into(), "QV1S0".into()), ("AE_BODY_HINT".into(), "QV2S0".into()), ("AE_CLEAR".into(), "QV3S0".into()), ("AE_HEADLINE".into(), "QV4S0".into()), ("AE_HEADLINE_HINT".into(), "QV5S0".into()), ("AE_REMOVE_TAG".into(), "QV6S0 {tag}".into()), ("AE_SAVE".into(), "QV7S0".into()), ("AE_SECTION".into(), "QV8S0".into()), ("AE_SECTION_HINT".into(), "QV9S0".into()), ("AE_STANDFIRST".into(), "QV10S0".into()), ("AE_STANDFIRST_HINT".into(), "QV11S0".into()), ("AE_SUBMIT".into(), "QV12S0".into()), ("AE_TAGS".into(), "QV13S0".into()), ("AE_TAG_HINT".into(), "QV14S0".into()), ("AE_TOOLS".into(), "QV15S0 | QV15S1 | QV15S2 | QV15S3 | QV15S4 | QV15S5 | QV15S6 | QV15S7 | QV15S8 | QV15S9".into()), ("AE_TOOL_NAMES".into(), "QV16S0 | QV16S1 | QV16S2 | QV16S3 | QV16S4 | QV16S5 | QV16S6 | QV16S7 | QV16S8 | QV16S9".into()), ("AE_WORDS".into(), "QV17S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(article_editor().headline("Flood").on_submit(move |h: &String| said.set(format!("send {h}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(article_editor().headline("Flood").on_submit(move |h: &String| said.set(format!("send {h}").into())))))
}

#[test]
fn article_editor_overrides_copy() {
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
