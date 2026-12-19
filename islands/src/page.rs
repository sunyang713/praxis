use crate::dom::{
    Done, Way, all, at_body, body, classed, closest, data, fetched, one, plain, report, walk,
};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::time::Duration;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Element, Event, EventSource, HtmlElement, HtmlInputElement, KeyboardEvent, MessageEvent,
    MouseEvent, Url,
};

fn local(url: &Url) -> String {
    format!("{}{}{}", url.pathname(), url.search(), url.hash())
}

pub async fn fill() -> Done {
    let page = body()?;
    let Some(pane) = one(&page, ".inspector .focus") else {
        return Ok(());
    };
    let here = Url::new(&window().location().href()?)?;
    let wanted = here.search_params().get("focus").unwrap_or_default();
    let shown = match (data(&pane, "asked") == wanted, wanted.is_empty()) {
        (true, _) => pane,
        (false, true) => {
            all(&page, "header .onfocus")
                .iter()
                .for_each(Element::remove);
            pane.set_inner_html("");
            pane.set_class_name("focus");
            pane.set_attribute("data-asked", "")?;
            pane.remove_attribute("data-key")?;
            pane
        }
        (false, false) => {
            let from = Url::new_with_base(
                &format!(
                    "{}{}/{}",
                    one(&page, ".inspector").map_or_else(String::new, |aside| data(&aside, "pane")),
                    String::from(js_sys::encode_uri_component(&wanted)),
                    here.search(),
                ),
                &here.href(),
            )?;
            let (_, reply) = fetched(&from.href()).await?;
            let fresh =
                one(&reply, ".focus").ok_or_else(|| JsValue::from_str("the reply has no pane"))?;
            let kept = one(&reply, ".held");
            std::iter::once(&fresh)
                .chain(&kept)
                .flat_map(|part| all(part, "a[href]:not([data-claim])"))
                .try_for_each(|link| {
                    Url::new_with_base(
                        &link.get_attribute("href").unwrap_or_default(),
                        &from.href(),
                    )
                    .and_then(|to| link.set_attribute("href", &local(&to)))
                })?;
            if let (Some(old), Some(new)) = (one(&page, "header .held"), kept) {
                old.replace_with_with_node_1(&document().adopt_node(&new)?)?;
            }
            let fresh: Element = document().adopt_node(&fresh)?.dyn_into()?;
            pane.replace_with_with_node_1(&fresh)?;
            fresh
        }
    };
    let key = data(&shown, "key");
    all(&page, ".drawing [data-key]")
        .iter()
        .try_for_each(|node| {
            classed(
                node,
                "focus",
                (!key.is_empty() && data(node, "key") == key).then_some(()),
            )
        })?;
    all(&page, "a[href]:not([data-claim])")
        .iter()
        .filter(|link| {
            link.closest(".stores, [data-root]")
                .ok()
                .flatten()
                .is_none()
        })
        .try_for_each(|link| {
            let to = Url::new_with_base(
                &link.get_attribute("href").unwrap_or_default(),
                &here.href(),
            )?;
            match (to.origin() == here.origin(), wanted.is_empty()) {
                (false, _) => Ok(()),
                (true, true) => {
                    to.search_params().delete("focus");
                    link.set_attribute("href", &local(&to))
                }
                (true, false) => {
                    to.search_params().set("focus", &wanted);
                    link.set_attribute("href", &local(&to))
                }
            }
        })?;
    if one(&page, ".canvas").is_none() {
        let near = web_sys::ScrollIntoViewOptions::new();
        near.set_block(web_sys::ScrollLogicalPosition::Nearest);
        if let Some(marked) = one(&page, ".drawing .focus") {
            marked.scroll_into_view_with_scroll_into_view_options(&near);
        }
    }
    window()
        .dispatch_event(&Event::new("praxis-focus")?)
        .map(|_| ())
}

pub fn onto(focus: &str) -> Done {
    let here = Url::new(&window().location().href()?)?;
    here.search_params().set("focus", focus);
    window()
        .history()?
        .push_state_with_url(&JsValue::NULL, "", Some(&local(&here)))?;
    spawn_local(async { report(fill().await) });
    Ok(())
}

fn fetching(page: &Element) -> Option<Element> {
    one(page, ".canvas").filter(|_| page.has_attribute("data-events"))
}

fn playing() -> Option<String> {
    window()
        .location()
        .hash()
        .ok()
        .filter(|hash| hash == "#play")
}

fn marked(on: &str) -> Done {
    one(&body()?, ".scrub .play").map_or(Ok(()), |play| play.set_attribute("data-on", on))
}

fn paused() -> Done {
    let here = Url::new(&window().location().href()?)?;
    here.set_hash("");
    window()
        .history()?
        .replace_state_with_url(&JsValue::NULL, "", Some(&local(&here)))?;
    marked("")
}

fn forth(page: &Element) -> Option<String> {
    one(page, ".scrub a[data-step=\"1\"]").and_then(|link| link.get_attribute("href"))
}

fn rolled() -> Done {
    let page = body()?;
    match (
        fetching(&page).is_some() || playing().is_none(),
        forth(&page),
    ) {
        (true, _) => Ok(()),
        (false, None) => paused(),
        (false, Some(_)) => {
            marked("1")?;
            set_timeout(
                || {
                    report(body().and_then(|page| {
                        forth(&page)
                            .filter(|_| playing().is_some())
                            .map_or(Ok(()), |href| {
                                window().location().replace(&format!("{href}#play"))
                            })
                    }));
                },
                Duration::from_millis(700),
            );
            Ok(())
        }
    }
}

fn clicked(event: &MouseEvent) -> Done {
    let page = body()?;
    if let Some(play) = plain(event)
        .and(closest(event, ".scrub a.play"))
        .filter(|_| fetching(&page).is_none())
    {
        event.prevent_default();
        return if playing().is_some() {
            paused()
        } else {
            window().location().assign(&format!(
                "{}#play",
                play.get_attribute("href").unwrap_or_default()
            ))
        };
    }
    let here = window().location().href()?;
    let focus = plain(event)
        .and(closest(event, "a[data-claim], [data-onto]"))
        .filter(|_| one(&page, ".inspector .focus").is_some())
        .map(
            |link| match (link.get_attribute("data-onto"), link.get_attribute("href")) {
                (Some(label), _) => Ok(Some(label)),
                (None, Some(href)) => {
                    Url::new_with_base(&href, &here).map(|to| to.search_params().get("focus"))
                }
                (None, None) => Ok(None),
            },
        )
        .transpose()?
        .flatten();
    match (focus, closest(event, ".order"), one(&page, ".items")) {
        (Some(focus), ..) => {
            event.prevent_default();
            onto(&focus)
        }
        (None, Some(order), Some(items)) => {
            let newest = items.class_list().toggle("newest")?;
            order.set_text_content(Some(if newest {
                "newest first"
            } else {
                "oldest first"
            }));
            Ok(())
        }
        _ => Ok(()),
    }
}

fn keyed(event: &KeyboardEvent) -> Done {
    let page = body()?;
    match (
        at_body(event),
        one(&page, ".canvas"),
        one(&page, ".items"),
        one(&page, ".order"),
    ) {
        (Some(_), None, Some(items), Some(_)) => {
            let rows = all(&items, ".item");
            let shown: Vec<Element> = if items.class_list().contains("newest") {
                rows.into_iter().rev().collect()
            } else {
                rows
            };
            match (event.key().as_str(), shown.is_empty()) {
                ("ArrowDown" | "j", false) => {
                    event.prevent_default();
                    walk(&shown, Way::Down).map(|_| ())
                }
                ("ArrowUp" | "k", false) => {
                    event.prevent_default();
                    walk(&shown, Way::Up).map(|_| ())
                }
                ("Enter", _) => {
                    shown
                        .iter()
                        .filter(|row| row.class_list().contains("on"))
                        .filter_map(|row| row.dyn_ref::<HtmlElement>())
                        .take(1)
                        .for_each(HtmlElement::click);
                    Ok(())
                }
                _ => Ok(()),
            }
        }
        _ => Ok(()),
    }
}

fn heard(event: &MessageEvent) -> Done {
    let page = body()?;
    match event.data().as_string() {
        Some(last) if last != data(&page, "last") => {
            page.set_attribute("data-last", &last)?;
            if one(&page, ".canvas").is_some() {
                window()
                    .dispatch_event(&Event::new("praxis-live")?)
                    .map(|_| ())
            } else {
                window().location().reload()
            }
        }
        _ => Ok(()),
    }
}

fn begin() -> Done {
    if let Some(events) = body()?.get_attribute("data-events") {
        let live =
            Closure::<dyn Fn(MessageEvent)>::new(|event: MessageEvent| report(heard(&event)));
        EventSource::new(&events)?
            .add_event_listener_with_callback("message", live.as_ref().unchecked_ref())?;
        live.forget();
    }
    spawn_local(async { report(fill().await) });
    report(rolled());
    drop(window_event_listener(ev::click, |event| {
        report(clicked(&event));
    }));
    drop(window_event_listener(ev::keydown, |event| {
        report(keyed(&event));
    }));
    drop(window_event_listener(ev::popstate, |_| {
        if body().is_ok_and(|page| one(&page, ".canvas").is_none()) {
            spawn_local(async { report(fill().await) });
        }
    }));
    drop(window_event_listener(ev::change, |event| {
        if let Some(form) = closest(&event, "section.levels input[name=level]")
            .and_then(|input| input.dyn_into::<HtmlInputElement>().ok())
            .and_then(|input| input.form())
        {
            report(form.request_submit());
        }
        if let Some(slider) = closest(&event, ".scrub input")
            .and_then(|input| input.dyn_into::<HtmlInputElement>().ok())
            .filter(|_| body().is_ok_and(|page| fetching(&page).is_none()))
        {
            report(
                window()
                    .location()
                    .href()
                    .and_then(|href| Url::new(&href))
                    .and_then(|here| {
                        here.search_params().set("at", &slider.value());
                        here.set_hash("");
                        window().location().assign(&local(&here))
                    }),
            );
        }
    }));
    Ok::<(), JsValue>(())
}

#[island]
pub fn Page() -> impl IntoView {
    Effect::new(|begun: Option<()>| {
        if begun.is_none() {
            report(begin());
        }
    });
}
