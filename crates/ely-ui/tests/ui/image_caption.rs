//! 1961 ImageCaption: generated from compose; renders and answers its checks.

use ely_nsh_media::{image_caption};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(image_caption().caption("Harbour").figure("1").on_open(move || said.set("open".into())))))
}

#[test]
fn image_caption_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Expand image").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IC_COUNTER".into(), "QV0S0 {n} {total}".into()), ("IC_CREDIT".into(), "QV1S0 {name}".into()), ("IC_KEYS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("IC_MISSING".into(), "QV3S0".into()), ("IC_OPEN".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(image_caption().caption("Harbour").figure("1").on_open(move || said.set("open".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(image_caption().caption("Harbour").figure("1").on_open(move || said.set("open".into())))))
}

#[test]
fn image_caption_overrides_copy() {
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
