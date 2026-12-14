//! 2160 WishlistGame: generated from compose; renders and answers its checks.

use ely_nsh_game::{wishlist_game};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wishlist_game().items(vec!["Cape".into()]).sale(vec![0]).on_remove(move |i: &u32| said.set(format!("remove {i}").into())))))
}

#[test]
fn wishlist_game_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ON SALE").unwrap(), "missing {}; on screen: {:?}", "text:ON SALE", app.screen().texts());
    app.press("label:Remove from wishlist").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove 0").unwrap(), "missing {}; on screen: {:?}", "text:said:remove 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WG_ALERTS".into(), "QV0S0".into()), ("WG_ALERTS_HINT".into(), "QV1S0".into()), ("WG_BUY".into(), "QV2S0".into()), ("WG_COUNT".into(), "QV3S0 {n}".into()), ("WG_REMOVE".into(), "QV4S0".into()), ("WG_SALE".into(), "QV5S0".into()), ("WG_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wishlist_game().items(vec!["Cape".into()]).sale(vec![0]).on_remove(move |i: &u32| said.set(format!("remove {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wishlist_game().items(vec!["Cape".into()]).sale(vec![0]).on_remove(move |i: &u32| said.set(format!("remove {i}").into())))))
}

#[test]
fn wishlist_game_overrides_copy() {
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
