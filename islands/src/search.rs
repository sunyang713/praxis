use crate::dom::{Done, all, at_body, body, closest, one, plain, report};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{DomParser, Response, SupportedType};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Hit {
    class: String,
    href: String,
    html: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Found {
    hits: Vec<Hit>,
    all: Option<String>,
}

async fn suggested(text: &str, kept: &str) -> Result<Found, JsValue> {
    let here = web_sys::Url::new(&window().location().href()?)?;
    let asked = web_sys::Url::new_with_base(
        &format!("/?q={}{kept}", String::from(js_sys::encode_uri_component(text))),
        &here.href(),
    )?;
    match here.search_params().get("at") {
        Some(at) => asked.search_params().set("at", &at),
        None => asked.search_params().delete("at"),
    }
    let response: Response = JsFuture::from(window().fetch_with_str(&asked.href()))
        .await?
        .dyn_into()?;
    let html = if response.ok() {
        JsFuture::from(response.text()?).await
    } else {
        Err(JsValue::from_f64(f64::from(response.status())))
    }?;
    let next = DomParser::new()?.parse_from_string(
        &html.as_string().unwrap_or_default(),
        SupportedType::TextHtml,
    )?;
    let page = next
        .body()
        .map(web_sys::Element::from)
        .ok_or_else(|| JsValue::from_str("the reply has no body"))?;
    Ok(Found {
        hits: all(&page, ".listing .items a.item")
            .iter()
            .take(8)
            .map(|card| Hit {
                class: card.class_name().replacen("item", "hit", 1),
                href: card.get_attribute("href").unwrap_or_default(),
                html: card.inner_html(),
            })
            .collect(),
        all: Some(format!(
            "{} · Enter opens the first, and the search lists them all",
            one(&page, ".listing h1")
                .and_then(|heading| heading.text_content())
                .unwrap_or_default()
        )),
    })
}

fn open(href: &str) -> Done {
    let list = web_sys::Url::new_with_base("/", &window().location().href()?)?;
    let hit = web_sys::Url::new_with_base(href, &list.href())?;
    match (
        one(&body()?, ".inspector .focus"),
        hit.search_params().get("focus"),
    ) {
        (Some(_), Some(focus)) => crate::page::onto(&focus),
        _ => window().location().assign(&hit.href()),
    }
}

#[island]
pub fn Search(value: String, kept: String, placeholder: String) -> impl IntoView {
    let found = RwSignal::new(Found::default());
    let on = RwSignal::new(0usize);
    let timer = RwSignal::new(None::<TimeoutHandle>);
    let input = NodeRef::<leptos::html::Input>::new();
    let kept = StoredValue::new(kept);
    let typed = move || {
        input
            .get_untracked()
            .map(|input| input.value().trim().to_owned())
    };
    let close = move || {
        found.set(Found::default());
        if let Some(input) = input.get_untracked() {
            report(input.blur());
        }
    };
    let suggest = move || match typed() {
        Some(text) if !text.is_empty() => spawn_local(async move {
            let shown = suggested(&text, &kept.get_value())
                .await
                .unwrap_or_else(|e| Found {
                    hits: Vec::new(),
                    all: Some(
                        e.as_string()
                            .or_else(|| e.as_f64().map(|status| status.to_string()))
                            .unwrap_or_else(|| format!("{e:?}")),
                    ),
                });
            if typed().as_deref() == Some(text.as_str()) {
                found.set(shown);
                on.set(0);
            }
        }),
        _ => found.set(Found::default()),
    };
    Effect::new(move |begun: Option<()>| {
        if begun.is_none() {
            drop(window_event_listener(ev::keydown, move |event| {
                if let (Some(_), "/", Some(input)) =
                    (at_body(&event), event.key().as_str(), input.get_untracked())
                {
                    event.prevent_default();
                    report(input.focus());
                    input.select();
                }
            }));
        }
    });
    view! {
        <input
            node_ref=input
            name="q"
            value=value
            placeholder=placeholder
            autocomplete="off"
            on:input=move |_| {
                if let Some(pending) = timer.get_untracked() {
                    pending.clear();
                }
                timer.set(set_timeout_with_handle(suggest, Duration::from_millis(140)).ok());
            }
            on:keydown=move |event| {
                let hits = found.with_untracked(|found| found.hits.clone());
                match (event.key().as_str(), hits.is_empty()) {
                    ("ArrowDown", false) => {
                        event.prevent_default();
                        on.set((on.get_untracked() + 1).min(hits.len() - 1));
                    }
                    ("ArrowUp", false) => {
                        event.prevent_default();
                        on.set(on.get_untracked().saturating_sub(1));
                    }
                    ("Enter", false) => {
                        if let Some(hit) = hits.get(on.get_untracked()) {
                            event.prevent_default();
                            close();
                            report(open(&hit.href));
                        }
                    }
                    ("Escape", _) => close(),
                    _ => {}
                }
            }
            on:blur=move |_| {
                set_timeout(move || found.set(Found::default()), Duration::from_millis(200));
            }
        />
        <div
            class="found"
            on:pointerdown=move |event| {
                if let (Some(_), Some(href)) = (
                    plain(&event),
                    closest(&event, ".hit").and_then(|hit| hit.get_attribute("href")),
                ) {
                    event.prevent_default();
                    close();
                    report(open(&href));
                }
            }
        >
            {move || {
                found
                    .with(|found| {
                        found
                            .hits
                            .iter()
                            .cloned()
                            .enumerate()
                            .map(|(index, hit)| {
                                view! {
                                    <a
                                        class=hit.class
                                        class:on=move || on.get() == index
                                        href=hit.href
                                        inner_html=hit.html
                                    ></a>
                                }
                            })
                            .collect_view()
                    })
            }}
            {move || found.with(|found| found.all.clone().map(|all| view! { <div class="all">{all}</div> }))}
        </div>
    }
}
