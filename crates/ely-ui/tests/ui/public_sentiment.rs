//! 2450 PublicSentiment: generated from compose; renders and answers its checks.

use ely_nsh_gov::{public_sentiment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_sentiment().moods(vec![vec![30.0], vec![50.0], vec![20.0]]).days(vec!["Mon".into()]).authors(vec!["@riverside".into()]).posts(vec!["New bus lane works well".into()]).times(vec!["10:02".into()]).on_more(move || said.set("more".into())))))
}

#[test]
fn public_sentiment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^New bus lane works well$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^New bus lane works well$/i", app.screen().texts());
    app.press("text:LOAD OLDER POSTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:more").unwrap(), "missing {}; on screen: {:?}", "text:said:more", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PT_MOODS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("PT_MORE".into(), "QV1S0".into()), ("PT_POSTS".into(), "QV2S0".into()), ("PT_TODAY".into(), "QV3S0".into()), ("PT_TOTAL".into(), "QV4S0".into()), ("PT_TREND".into(), "QV5S0".into()), ("PT_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_sentiment().moods(vec![vec![30.0], vec![50.0], vec![20.0]]).days(vec!["Mon".into()]).authors(vec!["@riverside".into()]).posts(vec!["New bus lane works well".into()]).times(vec!["10:02".into()]).on_more(move || said.set("more".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_sentiment().moods(vec![vec![30.0], vec![50.0], vec![20.0]]).days(vec!["Mon".into()]).authors(vec!["@riverside".into()]).posts(vec!["New bus lane works well".into()]).times(vec!["10:02".into()]).on_more(move || said.set("more".into())))))
}

#[test]
fn public_sentiment_overrides_copy() {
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
