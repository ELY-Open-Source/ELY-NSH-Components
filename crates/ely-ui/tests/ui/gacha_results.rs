//! 2154 GachaResults: generated from compose; renders and answers its checks.

use ely_nsh_game::{gacha_results};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gacha_results().names(vec!["Sora".into()]).rarities(vec![4]).fresh(vec![0]).on_again(move || said.set("again".into())))))
}

#[test]
fn gacha_results_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LEGENDARY").unwrap(), "missing {}; on screen: {:?}", "text:LEGENDARY", app.screen().texts());
    app.press("text:PULL AGAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:again").unwrap(), "missing {}; on screen: {:?}", "text:said:again", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GR_AGAIN".into(), "QV0S0".into()), ("GR_COUNT".into(), "QV1S0 {n}".into()), ("GR_DONE".into(), "QV2S0".into()), ("GR_NEW".into(), "QV3S0".into()), ("GR_NO_PICTURE".into(), "QV4S0".into()), ("GR_TIERS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4".into()), ("GR_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gacha_results().names(vec!["Sora".into()]).rarities(vec![4]).fresh(vec![0]).on_again(move || said.set("again".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gacha_results().names(vec!["Sora".into()]).rarities(vec![4]).fresh(vec![0]).on_again(move || said.set("again".into())))))
}

#[test]
fn gacha_results_overrides_copy() {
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
