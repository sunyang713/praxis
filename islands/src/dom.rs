use leptos::prelude::{document, window};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Animation, Element, Event, HtmlElement, MouseEvent, Node, Url};

pub type Done = Result<(), JsValue>;

pub const PACE: f64 = 125.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub fn report(done: Done) {
    done.unwrap_or_else(|e| web_sys::console::error_1(&e));
}

pub fn all(root: &Element, selector: &str) -> Vec<Element> {
    root.query_selector_all(selector).map_or_else(
        |_| Vec::new(),
        |list| {
            (0..list.length())
                .filter_map(|index| list.item(index))
                .filter_map(|node| node.dyn_into::<Element>().ok())
                .collect()
        },
    )
}

pub fn one(root: &Element, selector: &str) -> Option<Element> {
    root.query_selector(selector).ok().flatten()
}

pub fn find(root: &Element, selector: &str) -> Result<Element, JsValue> {
    one(root, selector).ok_or_else(|| JsValue::from_str(&format!("the page has no {selector}")))
}

pub fn body() -> Result<Element, JsValue> {
    document()
        .body()
        .map(Element::from)
        .ok_or_else(|| JsValue::from_str("the page has no body"))
}

pub fn data(node: &Element, name: &str) -> String {
    node.get_attribute(&format!("data-{name}"))
        .unwrap_or_default()
}

pub fn rect(node: &Element) -> Rect {
    node.dyn_ref::<HtmlElement>()
        .map_or_else(Rect::default, |node| Rect {
            x: f64::from(node.offset_left()),
            y: f64::from(node.offset_top()),
            w: f64::from(node.offset_width()),
            h: f64::from(node.offset_height()),
        })
}

pub fn room(node: &Element) -> (f64, f64) {
    (
        f64::from(node.client_width()),
        f64::from(node.client_height()),
    )
}

pub fn closest(event: &Event, selector: &str) -> Option<Element> {
    event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
        .and_then(|node| node.closest(selector).ok().flatten())
}

pub fn plain(event: &MouseEvent) -> Option<&MouseEvent> {
    (event.button() == 0
        && !event.meta_key()
        && !event.ctrl_key()
        && !event.shift_key()
        && !event.alt_key())
    .then_some(event)
}

pub fn at_body(event: &Event) -> Option<&Event> {
    let target = event.target().map(JsValue::from);
    let body = document().body().map(JsValue::from);
    (target.is_some() && target == body).then_some(event)
}

pub fn span(ms: f64) -> f64 {
    let still = window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches());
    if still { 0.0 } else { ms }
}

pub fn now() -> f64 {
    window().performance().map_or(0.0, |clock| clock.now())
}

pub fn classed<T>(node: &Element, class: &str, on: Option<T>) -> Done {
    node.class_list()
        .toggle_with_force(class, on.is_some())
        .map(|_| ())
}

pub fn styled(node: &Element, name: &str, value: &str) -> Done {
    node.dyn_ref::<HtmlElement>()
        .map_or(Ok(()), |node| node.style().set_property(name, value))
}

pub fn animate(node: &Element, frames: &str, options: &str) -> Result<Animation, JsValue> {
    js_sys::Reflect::get(node, &JsValue::from_str("animate"))?
        .dyn_into::<js_sys::Function>()?
        .call2(
            node,
            &js_sys::JSON::parse(frames)?,
            &js_sys::JSON::parse(options)?,
        )?
        .dyn_into()
}

#[derive(Clone, Copy, Debug)]
pub enum Way {
    Up,
    Down,
}

pub fn walk(rows: &[Element], way: Way) -> Result<Option<Element>, JsValue> {
    let index = match (
        rows.iter().position(|row| row.class_list().contains("on")),
        way,
    ) {
        (None, _) => 0,
        (Some(at), Way::Down) => (at + 1).min(rows.len().saturating_sub(1)),
        (Some(at), Way::Up) => at.saturating_sub(1),
    };
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_block(web_sys::ScrollLogicalPosition::Nearest);
    rows.iter()
        .enumerate()
        .try_for_each(|(at, row)| classed(row, "on", (at == index).then_some(())))?;
    Ok(rows.get(index).map(|next| {
        next.scroll_into_view_with_scroll_into_view_options(&options);
        next.clone()
    }))
}

pub async fn fetched(url: &str) -> Result<(web_sys::Document, Element), JsValue> {
    let response: web_sys::Response =
        wasm_bindgen_futures::JsFuture::from(window().fetch_with_str(url))
            .await?
            .dyn_into()?;
    let text = if response.ok() {
        wasm_bindgen_futures::JsFuture::from(response.text()?).await
    } else {
        Err(JsValue::from_f64(f64::from(response.status())))
    }?;
    let next = web_sys::DomParser::new()?.parse_from_string(
        &text.as_string().unwrap_or_default(),
        web_sys::SupportedType::TextHtml,
    )?;
    let page = next
        .body()
        .map(Element::from)
        .ok_or_else(|| JsValue::from_str("the reply has no body"))?;
    Ok((next, page))
}

pub fn path() -> Result<String, JsValue> {
    let location = window().location();
    Ok(format!("{}{}", location.pathname()?, location.search()?))
}

pub fn local(url: &Url) -> String {
    format!("{}{}{}", url.pathname(), url.search(), url.hash())
}

pub fn adopted(from: &Element) -> Result<js_sys::Array, JsValue> {
    let nodes = from.child_nodes();
    let children: Vec<Node> = (0..nodes.length())
        .filter_map(|index| nodes.item(index))
        .collect();
    children
        .iter()
        .map(|child| document().adopt_node(child))
        .collect()
}

pub fn pinned(root: &Element, base: &str) -> Done {
    let origin = Url::new(base)?.origin();
    all(root, "a[href]")
        .iter()
        .filter_map(|link| link.get_attribute("href").map(|href| (link, href)))
        .filter(|(_, href)| !href.starts_with(['?', '#']))
        .try_for_each(|(link, href)| {
            let to = Url::new_with_base(&href, base)?;
            if to.origin() == origin {
                link.set_attribute("href", &local(&to))
            } else {
                Ok(())
            }
        })
}

pub fn moment(at: &str) -> Result<String, JsValue> {
    let here = Url::new(&window().location().href()?)?;
    match one(&body()?, ".scrub[data-at]") {
        Some(scrub) => {
            let to = Url::new_with_base(&format!("{}{at}/", data(&scrub, "at")), &here.href())?;
            to.set_search(&here.search());
            Ok(format!("{}{}", to.pathname(), to.search()))
        }
        None => {
            here.search_params().set("at", at);
            Ok(format!("{}{}", here.pathname(), here.search()))
        }
    }
}
