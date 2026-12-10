//! 2160 WishlistGame: generated from compose; renders and answers its checks.

use ely_game::{wishlist_game};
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
