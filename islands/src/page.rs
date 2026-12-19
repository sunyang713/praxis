use crate::dom::{
    Done, PACE, Way, adopted, all, at_body, body, classed, closest, data, fetched, find, local,
    moment, now, one, pinned, plain, report, walk,
};
use crate::graph::Playing;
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

const STEPS: [&str; 2] = [".scrub [data-step=\"-1\"]", ".scrub [data-step=\"1\"]"];

#[derive(Clone, Copy)]
struct Moving {
    playing: RwSignal<Playing>,
    token: RwSignal<u32>,
}

#[derive(Clone, Copy)]
enum Toward {
    Back,
    Forth,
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

fn slider(root: &Element) -> Option<HtmlInputElement> {
    one(root, ".scrub input[type=range]").and_then(|input| input.dyn_into().ok())
}

fn movable(page: &Element) -> Option<HtmlInputElement> {
    slider(page).filter(|_| one(page, ".canvas").is_none())
}

fn number(text: &str) -> u32 {
    text.parse().unwrap_or(0)
}

fn marked(playing: Playing) -> Done {
    one(&body()?, ".scrub .play").map_or(Ok(()), |play| {
        play.set_attribute(
            "data-on",
            match playing {
                Playing::Playing => "1",
                Playing::Paused => "",
            },
        )
    })
}

fn halt(moving: Moving) -> Done {
    moving.playing.set(Playing::Paused);
    marked(Playing::Paused)
}

fn told(range: &HtmlInputElement) -> Done {
    one(&body()?, ".scrub .at").map_or(Ok(()), |at| {
        at.set_text_content(Some(&format!("{} / {}", range.value(), range.max())));
        Ok(())
    })
}

pub fn header(page: &Element, fresh: &Element, from: &str) -> Done {
    let paired = |selector: &str| one(page, selector).zip(one(fresh, selector));
    if let Some((old, new)) = paired("header .trustbox > .drop") {
        old.replace_with_with_node_1(&document().adopt_node(&new)?)?;
    }
    STEPS.into_iter().try_for_each(|selector| {
        paired(selector).map_or(Ok(()), |(old, new)| {
            match (old.has_attribute("href"), new.get_attribute("href")) {
                (true, Some(href)) => old.set_attribute("href", &href),
                _ => old.replace_with_with_node_1(&document().adopt_node(&new)?),
            }
        })
    })?;
    if let Some((old, href)) = paired(".scrub .play[href]")
        .and_then(|(old, new)| new.get_attribute("href").map(|href| (old, href)))
    {
        old.set_attribute("href", &href)?;
    }
    if let Some((old, new)) = paired(".scrub .at") {
        old.set_text_content(new.text_content().as_deref());
    }
    if let Some((old, new)) = paired(".scrub[data-at]") {
        old.set_attribute(
            "data-at",
            &local(&Url::new_with_base(&data(&new, "at"), from)?),
        )?;
    }
    if let Some((old, new)) = paired("header form") {
        all(&old, "input[type=hidden]")
            .iter()
            .for_each(Element::remove);
        all(&new, "input[type=hidden]")
            .iter()
            .try_for_each(|input| {
                old.append_child(&document().adopt_node(input)?)
                    .map(|_| ())
            })?;
    }
    let links = |root: &Element| -> Vec<Element> {
        all(root, "header a[href]")
            .into_iter()
            .filter(|link| {
                link.closest(".scrub, .trustbox > .drop")
                    .ok()
                    .flatten()
                    .is_none()
            })
            .collect()
    };
    let (olds, news) = (links(page), links(fresh));
    if olds.len() == news.len() {
        olds.iter().zip(&news).try_for_each(|(old, new)| {
            old.set_attribute("href", &new.get_attribute("href").unwrap_or_default())
        })
    } else {
        Err(JsValue::from_str(
            "the top of the page at the next position has other links than this page",
        ))
    }
}

async fn shown(moving: Moving, url: &str, at: u32, token: u32) -> Done {
    let began = now();
    let (next, fresh) = fetched(url).await?;
    if moving.token.get_untracked() != token {
        return Ok(());
    }
    let page = body()?;
    let here = window().location().href()?;
    let from = Url::new_with_base(url, &here)?.href();
    pinned(&page, &here)?;
    pinned(&fresh, &from)?;
    header(&page, &fresh, &from)?;
    let main = find(&page, "main")?;
    let scrolled: Vec<(&str, i32, i32)> = [".drawing", ".inspector"]
        .into_iter()
        .filter_map(|selector| {
            one(&main, selector).map(|pane| (selector, pane.scroll_top(), pane.scroll_left()))
        })
        .collect();
    main.replace_children_with_node(&adopted(&find(&fresh, "main")?)?);
    scrolled.iter().for_each(|(selector, top, left)| {
        if let Some(pane) = one(&main, selector) {
            pane.set_scroll_top(*top);
            pane.set_scroll_left(*left);
        }
    });
    document().set_title(&next.title());
    page.set_attribute("data-last", &data(&fresh, "last"))?;
    window()
        .history()?
        .replace_state_with_url(&JsValue::NULL, "", Some(url))?;
    fill().await?;
    match (moving.playing.get_untracked(), slider(&page)) {
        (Playing::Playing, Some(range)) if moving.token.get_untracked() == token => {
            if at < number(&range.max()) {
                set_timeout(
                    move || {
                        if moving.playing.get_untracked() == Playing::Playing
                            && moving.token.get_untracked() == token
                        {
                            report(go(moving, at + 1));
                        }
                    },
                    Duration::from_secs_f64((PACE - (now() - began)).max(0.0) / 1000.0),
                );
                Ok(())
            } else {
                halt(moving)
            }
        }
        _ => Ok(()),
    }
}

fn go(moving: Moving, at: u32) -> Done {
    let token = moving.token.get_untracked().wrapping_add(1);
    moving.token.set(token);
    if let Some(range) = slider(&body()?) {
        range.set_value(&at.to_string());
        told(&range)?;
    }
    let url = moment(&at.to_string())?;
    spawn_local(async move {
        let moved = shown(moving, &url, at, token).await;
        report(match moved {
            Err(e) if moving.token.get_untracked() == token => {
                web_sys::console::error_1(&e);
                window().location().assign(&url)
            }
            moved => moved,
        });
    });
    Ok(())
}

fn toggle(moving: Moving, range: &HtmlInputElement) -> Done {
    match moving.playing.get_untracked() {
        Playing::Playing => halt(moving),
        Playing::Paused => {
            let at = number(&range.value());
            moving.playing.set(Playing::Playing);
            marked(Playing::Playing)?;
            go(
                moving,
                if at < number(&range.max()) {
                    at + 1
                } else {
                    number(&range.min())
                },
            )
        }
    }
}

fn step(moving: Moving, range: &HtmlInputElement, toward: Toward) -> Done {
    halt(moving)?;
    let at = number(&range.value());
    let to = match toward {
        Toward::Back => at.saturating_sub(1).max(number(&range.min())),
        Toward::Forth => at.saturating_add(1).min(number(&range.max())),
    };
    if to == at { Ok(()) } else { go(moving, to) }
}

fn toward(stepper: &Element) -> Toward {
    match data(stepper, "step").as_str() {
        "-1" => Toward::Back,
        _ => Toward::Forth,
    }
}

fn ranged(event: &Event) -> Option<HtmlInputElement> {
    closest(event, ".scrub input")
        .and_then(|input| input.dyn_into::<HtmlInputElement>().ok())
        .filter(|_| body().is_ok_and(|page| movable(&page).is_some()))
}

fn clicked(moving: Moving, event: &MouseEvent) -> Done {
    let page = body()?;
    match (
        plain(event).and_then(|_| movable(&page)),
        closest(event, ".scrub .play"),
        closest(event, ".scrub [data-step]"),
    ) {
        (Some(range), Some(_), _) => {
            event.prevent_default();
            toggle(moving, &range)
        }
        (Some(range), None, Some(stepper)) => {
            event.prevent_default();
            step(moving, &range, toward(&stepper))
        }
        _ => chosen(event, &page),
    }
}

fn chosen(event: &MouseEvent, page: &Element) -> Done {
    let here = window().location().href()?;
    let focus = plain(event)
        .and(closest(event, "a[data-claim], [data-onto]"))
        .filter(|_| one(page, ".inspector .focus").is_some())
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
    match (focus, closest(event, ".order"), one(page, ".items")) {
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

fn keyed(moving: Moving, event: &KeyboardEvent) -> Done {
    let page = body()?;
    match (at_body(event), movable(&page), event.key().as_str()) {
        (Some(_), Some(range), "ArrowLeft") => {
            event.prevent_default();
            step(moving, &range, Toward::Back)
        }
        (Some(_), Some(range), "ArrowRight") => {
            event.prevent_default();
            step(moving, &range, Toward::Forth)
        }
        _ => walked(event, &page),
    }
}

fn walked(event: &KeyboardEvent, page: &Element) -> Done {
    match (
        at_body(event),
        one(page, ".canvas"),
        one(page, ".items"),
        one(page, ".order"),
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

fn begin(moving: Moving) -> Done {
    if let Some(events) = body()?.get_attribute("data-events") {
        let live =
            Closure::<dyn Fn(MessageEvent)>::new(|event: MessageEvent| report(heard(&event)));
        EventSource::new(&events)?
            .add_event_listener_with_callback("message", live.as_ref().unchecked_ref())?;
        live.forget();
    }
    spawn_local(async { report(fill().await) });
    drop(window_event_listener(ev::click, move |event| {
        report(clicked(moving, &event));
    }));
    drop(window_event_listener(ev::keydown, move |event| {
        report(keyed(moving, &event));
    }));
    drop(window_event_listener(ev::popstate, |_| {
        if body().is_ok_and(|page| one(&page, ".canvas").is_none()) {
            spawn_local(async { report(fill().await) });
        }
    }));
    drop(window_event_listener(ev::input, move |event| {
        if let Some(range) = ranged(&event) {
            report(halt(moving).and_then(|()| told(&range)));
        }
    }));
    drop(window_event_listener(ev::change, move |event| {
        if let Some(form) = closest(&event, "section.levels input[name=level]")
            .and_then(|input| input.dyn_into::<HtmlInputElement>().ok())
            .and_then(|input| input.form())
        {
            report(form.request_submit());
        }
        if let Some(range) = ranged(&event) {
            report(halt(moving).and_then(|()| go(moving, number(&range.value()))));
        }
    }));
    Ok::<(), JsValue>(())
}

#[island]
pub fn Page() -> impl IntoView {
    let moving = Moving {
        playing: RwSignal::new(Playing::Paused),
        token: RwSignal::new(0),
    };
    Effect::new(move |begun: Option<()>| {
        if begun.is_none() {
            report(begin(moving));
        }
    });
}
