//! 2057 SeoPanel: generated from compose; renders and answers its checks.

use ely_nsh_media::{seo_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(seo_panel().title("Floods hit the coast").score(72.0))))
}

#[test]
fn seo_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/20\\/60/").unwrap(), "missing {}; on screen: {:?}", "text:/20\\/60/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SE_DESCRIPTION".into(), "QV0S0".into()), ("SE_LENGTH".into(), "QV1S0 {n} {max}".into()), ("SE_MARKS".into(), "QV2S0 | QV2S1".into()), ("SE_PHRASE".into(), "QV3S0".into()), ("SE_PHRASE_HINT".into(), "QV4S0".into()), ("SE_PREVIEW".into(), "QV5S0".into()), ("SE_PREVIEW_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("SE_SCORE".into(), "QV7S0".into()), ("SE_SLUG".into(), "QV8S0".into()), ("SE_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(seo_panel().title("Floods hit the coast").score(72.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(seo_panel().title("Floods hit the coast").score(72.0))))
}

#[test]
fn seo_panel_overrides_copy() {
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
