//! 2153 GachaBanner: generated from compose; renders and answers its checks.

use ely_nsh_game::{gacha_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gacha_banner().featured("Sora").cost(160).on_pull(move |n: &u32| said.set(format!("pull {n}").into())))))
}

#[test]
fn gacha_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/1600/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pull 10").unwrap(), "missing {}; on screen: {:?}", "text:said:pull 10", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GB_ENDS".into(), "QV0S0".into()), ("GB_NO_ART".into(), "QV1S0".into()), ("GB_OVER".into(), "QV2S0".into()), ("GB_PULL".into(), "QV3S0 {n} {cost}".into()), ("GB_RATE".into(), "QV4S0 {rate}".into()), ("GB_UNITS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gacha_banner().featured("Sora").cost(160).on_pull(move |n: &u32| said.set(format!("pull {n}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gacha_banner().featured("Sora").cost(160).on_pull(move |n: &u32| said.set(format!("pull {n}").into())))))
}

#[test]
fn gacha_banner_overrides_copy() {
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
