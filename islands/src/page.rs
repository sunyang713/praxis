use crate::dom::{Done, Way, all, at_body, body, closest, data, one, report, styled, walk};
use leptos::ev;
use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Element, Event, EventSource, HtmlInputElement, KeyboardEvent, MessageEvent, MouseEvent, Node,
};

fn clicked(event: &MouseEvent) -> Done {
    let page = body()?;
    let target = event
        .target()
        .and_then(|target| target.dyn_into::<Node>().ok());
    all(&page, "details.named-views[open]")
        .iter()
        .filter(|menu| !menu.contains(target.as_ref()))
        .try_for_each(|menu| menu.remove_attribute("open"))?;
    match (
        one(&page, ".canvas"),
        closest(event, "a[data-claim]"),
        closest(event, ".order"),
        one(&page, ".items"),
    ) {
        (None, Some(link), ..) => styled(&link, "view-transition-name", "focus"),
        (None, None, Some(order), Some(items)) => {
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
    let tabs = all(&page, ".tabs a");
    let turn = [("v", 1), ("V", tabs.len().saturating_sub(1))]
        .into_iter()
        .find(|(key, _)| {
            event.key() == *key && !event.meta_key() && !event.ctrl_key() && !event.alt_key()
        })
        .and_then(|(_, by)| {
            tabs.iter()
                .position(|tab| tab.class_list().contains("on"))
                .and_then(|on| tabs.get((on + by) % tabs.len()))
                .and_then(|tab| tab.get_attribute("href"))
        });
    match (
        at_body(event).and(turn),
        at_body(event),
        one(&page, ".canvas"),
        one(&page, ".items"),
        one(&page, ".order"),
    ) {
        (Some(href), ..) => window().location().assign(&href),
        (None, Some(_), None, Some(items), Some(_)) => {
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
                ("Enter", _) => shown
                    .iter()
                    .find(|row| row.class_list().contains("on"))
                    .and_then(|row| row.get_attribute("href"))
                    .map_or(Ok(()), |href| window().location().assign(&href)),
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
    drop(window_event_listener(ev::click, |event| {
        report(clicked(&event));
    }));
    drop(window_event_listener(ev::keydown, |event| {
        report(keyed(&event));
    }));
    drop(window_event_listener(ev::change, |event| {
        if let Some(form) = closest(&event, "section.levels input[name=level]")
            .and_then(|input| input.dyn_into::<HtmlInputElement>().ok())
            .and_then(|input| input.form())
        {
            report(form.request_submit());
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
