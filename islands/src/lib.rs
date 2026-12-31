use futures_channel::mpsc::{UnboundedSender, unbounded};
use futures_util::StreamExt;
use praxis_scene::camera::{self, Camera};
use praxis_scene::{
    Item, Marks, Render, Scene, State, Surface, World, acted, encode, item, opening, probe, real,
    renders, scene, summary, world,
};
use std::collections::BTreeMap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AddEventListenerOptions, CssTransition, Document, Element, Event, EventSource, EventTarget,
    HtmlElement, HtmlInputElement, HtmlOptionElement, HtmlSelectElement, KeyboardEvent,
    KeyframeEffect, MessageEvent, MouseEvent, NodeList, PointerEvent, Response, WheelEvent,
    Window,
};

const SVG: &str = "http://www.w3.org/2000/svg";

const SLOP: f64 = 4.0;

struct Drag {
    start: Camera,
    x: f64,
    y: f64,
    slack: f64,
    stage: Element,
    pointer: i32,
}

#[derive(Clone, Copy)]
struct Finger {
    x: f64,
    y: f64,
    left: f64,
    top: f64,
    far: f64,
}

type Done = Result<(), JsValue>;

struct Held {
    world: Rc<World>,
    stream: Vec<u8>,
    file: String,
}

struct App {
    window: Window,
    document: Document,
    root: Element,
    events: UnboundedSender<Step>,
}

struct Model {
    stores: Vec<String>,
    renders: BTreeMap<String, Render>,
    pages: &'static [Surface],
    motion: u32,
    held: BTreeMap<String, Held>,
    state: State,
    last: Vec<Item>,
    camera: Vec<Camera>,
    fitted: Vec<Camera>,
    scale: Vec<f64>,
    drag: Vec<Drag>,
    fingers: BTreeMap<i32, Finger>,
    travel: f64,
    scrubbing: Vec<i32>,
    playing: Vec<i32>,
    typing: Vec<i32>,
    settling: Vec<i32>,
    feed: Vec<EventSource>,
}

type Effect = Box<dyn FnOnce(&Rc<App>, &Model)>;

type Step = Box<dyn FnOnce(Model) -> (Model, Vec<Effect>)>;

fn effect(run: impl FnOnce(&Rc<App>, &Model) + 'static) -> Effect {
    Box::new(run)
}

fn send(app: &App, step: impl FnOnce(Model) -> (Model, Vec<Effect>) + 'static) {
    app.events.unbounded_send(Box::new(step)).unwrap();
}

fn led((model, effects): (Model, Vec<Effect>), first: Effect) -> (Model, Vec<Effect>) {
    (model, std::iter::once(first).chain(effects).collect())
}

fn report(done: Done) {
    done.unwrap_or_else(|e| web_sys::console::error_1(&e));
}

fn told(message: &str) -> JsValue {
    JsValue::from_str(message)
}

fn each(list: &NodeList) -> Vec<Element> {
    (0..list.length())
        .filter_map(|index| list.item(index))
        .filter_map(|node| node.dyn_into::<Element>().ok())
        .collect()
}

fn offspring(parent: &Element) -> Vec<Element> {
    let children = parent.children();
    (0..children.length())
        .filter_map(|index| children.item(index))
        .collect()
}

fn named(item: &Item, index: usize) -> String {
    if item.key.is_empty() {
        format!("{} {index}", item.tag)
    } else {
        format!("{}:{}", item.tag, item.key)
    }
}

fn attribute(el: &Element, name: &str, value: &str) -> Done {
    if value.is_empty() {
        el.remove_attribute(name)
    } else {
        el.set_attribute(name, value)
    }
}

fn later(app: &App, wait: i32, then: impl FnOnce() + 'static) -> Result<i32, JsValue> {
    app.window
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            Closure::once_into_js(then).unchecked_ref(),
            wait,
        )
}

fn dress(app: &App, el: &Element, old: Option<&Item>, item: &Item) -> Done {
    let changed = |get: fn(&Item) -> &String| old.is_none_or(|old| get(old) != get(item));
    if changed(|item| &item.class) {
        el.set_attribute("class", &item.class)?;
    }
    if changed(|item| &item.key) {
        attribute(el, "data-key", &item.key)?;
    }
    if changed(|item| &item.title) {
        attribute(
            el,
            if item.tag == "input" {
                "placeholder"
            } else {
                "title"
            },
            &item.title,
        )?;
    }
    if old.is_none_or(|old| old.place != item.place) {
        match (item.tag, item.place) {
            ("line", Some([x1, y1, x2, y2])) => {
                [("x1", x1), ("y1", y1), ("x2", x2), ("y2", y2)]
                    .iter()
                    .try_for_each(|(name, value)| el.set_attribute(name, &value.to_string()))?;
            }
            (_, Some([x, y, w, h])) => el.set_attribute(
                "style",
                &format!("left:{x}px;top:{y}px;width:{w}px;height:{h}px"),
            )?,
            (_, None) => el.remove_attribute("style")?,
        }
    }
    match (item.tag, item.children.is_empty()) {
        ("input", _) => {
            if let Some(input) = el.dyn_ref::<HtmlInputElement>()
                && app.document.active_element().as_ref() != Some(el)
                && input.value() != item.text
            {
                input.set_value(&item.text);
            }
        }
        ("select", _) => {}
        (_, true) => {
            if changed(|item| &item.text) || old.is_some_and(|old| !old.children.is_empty()) {
                el.set_text_content(Some(&item.text));
            }
        }
        (_, false) => {
            if old.is_some_and(|old| old.children.is_empty() && !old.text.is_empty()) {
                el.set_text_content(None);
            }
        }
    }
    if let Some(option) = el.dyn_ref::<HtmlOptionElement>() {
        option.set_selected(item.class == "on");
    }
    Ok(())
}

fn leave(app: &App, el: &Element, clock: u32) {
    if clock == 0 {
        el.remove();
    } else {
        let gone = el.clone();
        report(el.class_list().add_1("leaving").and_then(|()| {
            later(app, i32::try_from(clock).unwrap_or(0), move || gone.remove()).map(drop)
        }));
    }
}

fn sync(app: &App, parent: &Element, old: &[Item], new: &[Item], clock: u32) -> Vec<Element> {
    if old == new {
        Vec::new()
    } else {
        let live: Vec<Element> = offspring(parent)
            .into_iter()
            .filter(|el| !el.class_list().contains("leaving"))
            .collect();
        let known: BTreeMap<String, &Element> = live
            .iter()
            .flat_map(|el| match el.get_attribute("data-slot") {
                Some(slot) => vec![(slot, el)],
                None => Vec::new(),
            })
            .collect();
        let before: BTreeMap<String, &Item> = old
            .iter()
            .enumerate()
            .map(|(index, item)| (named(item, index), item))
            .collect();
        let kept: Vec<(Element, Vec<Element>)> = new
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let slot = named(item, index);
                let was = match (known.contains_key(&slot), before.get(&slot)) {
                    (true, Some(was)) => Some(*was),
                    _ => None,
                };
                let el = match known.get(&slot) {
                    Some(el) => (*el).clone(),
                    None => {
                        let made = match item.tag {
                            "svg" | "line" => app.document.create_element_ns(Some(SVG), item.tag),
                            tag => app.document.create_element(tag),
                        }
                        .unwrap();
                        report(made.set_attribute("data-slot", &slot));
                        made
                    }
                };
                let within = if was == Some(item) {
                    Vec::new()
                } else {
                    report(dress(app, &el, was, item));
                    sync(
                        app,
                        &el,
                        match was {
                            Some(was) => was.children.as_slice(),
                            None => &[],
                        },
                        &item.children,
                        clock,
                    )
                };
                match (known.contains_key(&slot), clock) {
                    (false, 1..) => {
                        report(el.class_list().add_1("entering"));
                        (el.clone(), within.into_iter().chain([el]).collect())
                    }
                    _ => (el, within),
                }
            })
            .collect();
        let now: Vec<Element> = kept.iter().map(|(el, _)| el.clone()).collect();
        if live != now {
            live.iter()
                .filter(|el| !now.contains(el))
                .for_each(|el| leave(app, el, clock));
            drop(now.iter().rev().fold(None::<Element>, |next, el| {
                if el.parent_element() != Some(parent.clone()) || follower(el) != next {
                    drop(
                        parent
                            .insert_before(
                                el,
                                match &next {
                                    Some(next) => Some::<&web_sys::Node>(next),
                                    None => None,
                                },
                            )
                            .unwrap(),
                    );
                }
                Some(el.clone())
            }));
        }
        kept.into_iter().flat_map(|(_, entered)| entered).collect()
    }
}

fn follower(el: &Element) -> Option<Element> {
    std::iter::successors(el.next_element_sibling(), |next| next.next_element_sibling())
        .find(|next| !next.class_list().contains("leaving"))
}

fn chosen(stores: &[String], state: &State) -> String {
    match (state.store.as_str(), stores.first()) {
        ("", Some(first)) => first.clone(),
        _ => state.store.clone(),
    }
}

fn left(model: &Model) -> usize {
    match model.held.get(&chosen(&model.stores, &model.state)) {
        Some(held) => held
            .world
            .whole
            .actions
            .len()
            .saturating_sub(held.world.basis(&model.state).count),
        None => 0,
    }
}

fn far(stage: &Element) -> f64 {
    let around = stage.get_bounding_client_rect();
    match stage.first_element_child() {
        Some(plane) => match plane.dyn_ref::<HtmlElement>() {
            Some(plane) => camera::clamp(
                0.001,
                camera::FAR,
                (around.width() / f64::from(plane.offset_width().max(1)))
                    .min(around.height() / f64::from(plane.offset_height().max(1)))
                    / 8.0,
            ),
            None => camera::FAR,
        },
        None => camera::FAR,
    }
}

fn frame(app: &Rc<App>, model: &Model) {
    match app
        .document
        .query_selector(".surface:not(.leaving) > .stage > .plane")
        .unwrap()
    {
        Some(plane) => match plane.parent_element() {
            Some(stage) => {
                let room = (
                    f64::from(stage.client_width()),
                    f64::from(stage.client_height()),
                );
                let aimed: Vec<Camera> = match (
                    model.camera.first(),
                    opening(&model.last, room),
                    model.scale.first(),
                ) {
                    (Some(camera), _, Some(scale)) => vec![camera::zoomed(
                        *camera,
                        (room.0 / 2.0, room.1 / 2.0),
                        *scale,
                    )],
                    (Some(camera), _, None) => vec![*camera],
                    (None, Some(camera), _) => vec![camera],
                    (None, None, _) => Vec::new(),
                };
                match (aimed.first(), plane.dyn_ref::<HtmlElement>()) {
                    (Some(&aim), Some(plane)) => {
                        report(
                            plane
                                .style()
                                .set_property("transform", &camera::transform(aim)),
                        );
                        report(plane.style().set_property("--zoom", &aim.s.to_string()));
                        report(
                            plane
                                .style()
                                .set_property("--text", &model.state.text.ratio().to_string()),
                        );
                    }
                    _ => (),
                }
                app.document.get_animations().iter().for_each(|animation| {
                    match animation.dyn_into::<CssTransition>() {
                        Ok(transition) => match (
                            transition.transition_property().as_str(),
                            transition.effect(),
                        ) {
                            (
                                "opacity" | "transform" | "translate" | "rotate" | "scale"
                                | "filter" | "backdrop-filter",
                                Some(effect),
                            ) => match effect.dyn_into::<KeyframeEffect>() {
                                Ok(effect) => match effect.target() {
                                    Some(target) => match target.dyn_into::<web_sys::Node>() {
                                        Ok(mark) => {
                                            if plane.contains(Some(&mark)) {
                                                report(transition.finish());
                                            }
                                        }
                                        Err(_) => (),
                                    },
                                    None => (),
                                },
                                Err(_) => (),
                            },
                            _ => (),
                        },
                        Err(_) => (),
                    }
                });
                send(app, move |model| {
                    (
                        Model {
                            fitted: match model.camera.first() {
                                Some(_) => model.fitted,
                                None => aimed.clone(),
                            },
                            camera: aimed,
                            scale: Vec::new(),
                            ..model
                        },
                        Vec::new(),
                    )
                });
            }
            None => (),
        },
        None => send(app, |model| {
            (
                Model {
                    camera: Vec::new(),
                    ..model
                },
                Vec::new(),
            )
        }),
    }
}

fn lit(app: &Rc<App>, model: &Model) {
    match app.document.query_selector(".play").unwrap() {
        Some(button) => report(attribute(
            &button,
            "data-on",
            match model.playing.first() {
                Some(_) => "1",
                None => "0",
            },
        )),
        None => (),
    }
}

fn readout(app: &App, text: String) {
    match app.document.query_selector(".readout").unwrap() {
        Some(readout) => readout.set_text_content(Some(&text)),
        None => (),
    }
}

fn replaced(app: &App, url: String) {
    let history = app.window.history().unwrap();
    report(history.replace_state_with_url(&JsValue::NULL, "", Some(&url)));
}

fn failed(cause: &str) -> Scene {
    Scene {
        title: "Praxis".to_owned(),
        root: item("main", "failed").with([
            item("h1", "").text("praxis wui could not draw the store"),
            item("pre", "").text(cause),
        ]),
        ..Scene::default()
    }
}

fn draw(model: Model, from: &[State]) -> (Model, Vec<Effect>) {
    let name = chosen(&model.stores, &model.state);
    let state = State {
        render: match model.renders.get(&encode(&name)) {
            Some(render) => render.clone(),
            None => Render::default(),
        },
        ..model.state.clone()
    };
    let drawn = match model.held.get(&name) {
        Some(held) => match match from.first() {
            Some(before) => held
                .world
                .marks(&held.world.basis(before), &held.world.basis(&state)),
            None => Ok(Rc::new(Marks::new())),
        } {
            Ok(marks) => match scene(&held.world, &model.stores, &state, &marks, model.pages) {
                Ok(drawn) => drawn,
                Err(e) => failed(&e),
            },
            Err(e) => failed(&e),
        },
        None => failed(&format!(
            "the store {name} is not loaded; the console has the cause"
        )),
    };
    (
        Model {
            last: vec![drawn.root],
            ..model
        },
        vec![effect(move |app, next| {
            app.document.set_title(&drawn.title);
            let entered = sync(
                app,
                &app.root,
                &model.last,
                &next.last,
                drawn.clock * next.motion,
            );
            drop(app.root.get_bounding_client_rect());
            entered
                .iter()
                .for_each(|el: &Element| report(el.class_list().remove_1("entering")));
            each(&app.document.query_selector_all("[data-mark]").unwrap())
                .iter()
                .for_each(|el| report(el.remove_attribute("data-mark")));
            drop(app.root.get_bounding_client_rect());
            drawn.marks.iter().for_each(|(key, mark)| {
                match app
                    .document
                    .query_selector_all(&format!("[data-key=\"{key}\"]"))
                {
                    Ok(shown) => each(&shown)
                        .iter()
                        .for_each(|el| report(el.set_attribute("data-mark", mark))),
                    Err(e) => web_sys::console::error_1(&e),
                }
            });
            barred(app, thinned);
            frame(app, next);
            lit(app, next);
        })],
    )
}

fn path(app: &App, target: &Element) -> Vec<String> {
    std::iter::successors(target.closest("[data-slot]").unwrap(), |el| {
        el.parent_element()
    })
    .take_while(|el| *el != app.root)
    .filter_map(|el| el.get_attribute("data-slot"))
    .collect()
}

fn trail<'a>(last: &'a [Item], slots: &[String]) -> Vec<&'a Item> {
    slots
        .iter()
        .rev()
        .fold(
            (Vec::new(), last),
            |(found, level): (Vec<&'a Item>, &'a [Item]), slot| match level
                .iter()
                .enumerate()
                .find(|(index, item)| [named(item, *index)].contains(slot))
            {
                Some((_, item)) => (
                    std::iter::once(item).chain(found).collect(),
                    item.children.as_slice(),
                ),
                None => (found, &[]),
            },
        )
        .0
}

fn aimed(event: &Event) -> Option<Element> {
    event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
}

fn arrived(model: Model, store: &str, data: &str) -> (Model, Vec<Effect>) {
    let (offset, hex) = data.split_once(' ').unwrap_or((data, ""));
    let more: Vec<u8> = (0..hex.len() / 2)
        .filter_map(|at| {
            hex.get(2 * at..2 * at + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect();
    match (model.held.get(store), offset.parse::<usize>()) {
        (Some(held), Ok(offset)) => {
            let stream: Vec<u8> = held
                .stream
                .iter()
                .chain(
                    more.iter()
                        .skip(match held.stream.len().checked_sub(offset) {
                            Some(known) => known,
                            None => more.len(),
                        }),
                )
                .copied()
                .collect();
            if stream.len() > held.stream.len() {
                match world(&stream, &held.file) {
                    Ok(made) => {
                        let before = State {
                            at: Some(match model.state.at {
                                Some(at) => at,
                                None => held.world.whole.actions.len(),
                            }),
                            ..model.state.clone()
                        };
                        let file = held.file.clone();
                        let grown = Model {
                            held: model
                                .held
                                .into_iter()
                                .chain([(
                                    store.to_owned(),
                                    Held {
                                        world: Rc::new(made),
                                        stream,
                                        file,
                                    },
                                )])
                                .collect(),
                            ..model
                        };
                        if [chosen(&grown.stores, &grown.state)].contains(&store.to_owned()) {
                            draw(grown, &[before])
                        } else {
                            (grown, Vec::new())
                        }
                    }
                    Err(e) => (
                        model,
                        vec![effect(move |_, _| web_sys::console::error_1(&told(&e)))],
                    ),
                }
            } else {
                (model, Vec::new())
            }
        }
        _ => (model, Vec::new()),
    }
}

fn listen(app: &Rc<App>, next: &Model, name: &str) -> Done {
    let after = match next.held.get(name) {
        Some(held) => held.stream.len(),
        None => 0,
    };
    let source = EventSource::new(&format!("events?store={}&after={after}", encode(name)))?;
    let store = name.to_owned();
    on::<MessageEvent>(
        Rc::clone(app),
        &source,
        "message",
        move |app, event| match (store.clone(), event.data().as_string()) {
            (store, Some(data)) => send(app, move |model| arrived(model, &store, &data)),
            (_, None) => (),
        },
    );
    send(app, move |model| {
        (
            Model {
                feed: vec![source],
                ..model
            },
            Vec::new(),
        )
    });
    Ok(())
}

fn opened(model: Model, store: String) -> (Model, Vec<Effect>) {
    led(
        draw(
            Model {
                camera: Vec::new(),
                feed: Vec::new(),
                ..model
            },
            &[],
        ),
        effect(move |app, next| {
            model.feed.iter().for_each(EventSource::close);
            report(listen(app, next, &store));
        }),
    )
}

async fn fetched(window: &Window, url: &str) -> Result<Vec<u8>, JsValue> {
    let response: Response = JsFuture::from(window.fetch_with_str(url))
        .await?
        .dyn_into()?;
    if response.ok() {
        Ok(js_sys::Uint8Array::new(&JsFuture::from(response.array_buffer()?).await?).to_vec())
    } else {
        Err(told(&format!(
            "{url}: the server answered {}",
            response.status()
        )))
    }
}

fn enter(model: Model) -> (Model, Vec<Effect>) {
    let name = chosen(&model.stores, &model.state);
    if model.held.contains_key(&name) {
        opened(model, name)
    } else {
        (
            model,
            vec![effect(move |app, _| {
                let app = Rc::clone(app);
                spawn_local(async move {
                    let loaded = match fetched(&app.window, &format!("{}.log", encode(&name)))
                        .await
                    {
                        Ok(stream) => {
                            match fetched(&app.window, &format!("{}.view", encode(&name))).await {
                                Ok(file) => {
                                    Ok((stream, String::from_utf8_lossy(&file).into_owned()))
                                }
                                Err(e) => Err(e),
                            }
                        }
                        Err(e) => Err(e),
                    };
                    send(&app, move |model| {
                        match match loaded {
                            Ok((stream, file)) => match world(&stream, &file) {
                                Ok(made) => Ok(Held {
                                    world: Rc::new(made),
                                    stream,
                                    file,
                                }),
                                Err(e) => Err(told(&e)),
                            },
                            Err(e) => Err(e),
                        } {
                            Ok(held) => opened(
                                Model {
                                    held: model
                                        .held
                                        .into_iter()
                                        .chain([(name.clone(), held)])
                                        .collect(),
                                    ..model
                                },
                                name,
                            ),
                            Err(e) => led(
                                draw(model, &[]),
                                effect(move |_, _| web_sys::console::error_1(&e)),
                            ),
                        }
                    });
                });
            })],
        )
    }
}

fn shown(model: Model, before: &State) -> (Model, Vec<Effect>) {
    let turned = Model {
        camera: if [&before.view].contains(&&model.state.view)
            && before.hood == model.state.hood
        {
            model.camera.clone()
        } else {
            Vec::new()
        },
        ..model
    };
    led(
        if [chosen(&turned.stores, before)].contains(&chosen(&turned.stores, &turned.state)) {
            draw(turned, std::slice::from_ref(before))
        } else {
            enter(turned)
        },
        effect(|app, _| readout(app, String::new())),
    )
}

fn timed(
    app: &Rc<App>,
    wait: i32,
    step: impl FnOnce(Model) -> (Model, Vec<Effect>) + 'static,
    keep: fn(Model, Vec<i32>) -> Model,
) {
    let heard = Rc::clone(app);
    let handle = later(app, wait, move || send(&heard, step)).unwrap();
    send(app, move |model| (keep(model, vec![handle]), Vec::new()));
}

fn act(model: Model, what: &str) -> (Model, Vec<Effect>) {
    match model.held.get(&chosen(&model.stores, &model.state)) {
        Some(held) => {
            let next = acted(&held.world, &model.state, what);
            if next == model.state {
                (model, Vec::new())
            } else {
                led(
                    shown(
                        Model {
                            state: State::parse(&next.to_string()),
                            settling: Vec::new(),
                            ..model
                        },
                        &model.state.clone(),
                    ),
                    effect(move |app, _| {
                        model
                            .settling
                            .iter()
                            .for_each(|handle| app.window.clear_timeout_with_handle(*handle));
                        timed(
                            app,
                            300,
                            |model| {
                                (
                                    Model {
                                        settling: Vec::new(),
                                        ..model
                                    },
                                    vec![effect(|app, next| {
                                        replaced(app, format!("?{}", next.state));
                                    })],
                                )
                            },
                            |model, settling| Model { settling, ..model },
                        );
                    }),
                )
            }
        }
        None => (model, Vec::new()),
    }
}

fn follow(app: &Rc<App>, slots: Vec<String>) {
    send(app, move |model| {
        let tools: Vec<Step> = trail(&model.last, &slots)
            .into_iter()
            .filter(|_| model.travel < SLOP)
            .flat_map(|item| -> Vec<Step> {
                match item.key.as_str() {
                    "canvas-fit" => vec![Box::new(refitted)],
                    "canvas-actual" => vec![Box::new(|model: Model| {
                        (
                            Model {
                                scale: vec![1.0],
                                ..model
                            },
                            vec![effect(frame)],
                        )
                    })],
                    _ => Vec::new(),
                }
            })
            .collect();
        match trail(&model.last, &slots)
            .into_iter()
            .filter(|_| model.travel < SLOP)
            .find_map(|item| match &item.to {
                Some(to) => Some(to.clone()),
                None => None,
            }) {
            Some(to) => led(
                shown(
                    Model {
                        state: State::parse(&to),
                        settling: Vec::new(),
                        ..model
                    },
                    &model.state.clone(),
                ),
                effect(move |app, next| {
                    model.settling.iter().for_each(|handle| {
                        app.window.clear_timeout_with_handle(*handle);
                        replaced(app, format!("?{}", model.state));
                    });
                    let (history, url) =
                        (app.window.history().unwrap(), format!("?{}", next.state));
                    report(history.push_state_with_url(&JsValue::NULL, "", Some(&url)));
                }),
            ),
            None => tools
                .into_iter()
                .take(1)
                .fold((model, Vec::new()), |(model, _), step| step(model)),
        }
    });
}

fn refitted(model: Model) -> (Model, Vec<Effect>) {
    (
        Model {
            camera: Vec::new(),
            ..model
        },
        vec![effect(frame)],
    )
}

fn paused(model: Model) -> (Model, Vec<Effect>) {
    (
        Model {
            playing: Vec::new(),
            ..model
        },
        vec![
            effect(move |app, _| {
                model
                    .playing
                    .iter()
                    .for_each(|handle| app.window.clear_interval_with_handle(*handle));
            }),
            effect(lit),
        ],
    )
}

fn advance(model: Model) -> (Model, Vec<Effect>) {
    match left(&model) {
        0 => paused(model),
        _ => act(model, "step 1"),
    }
}

fn play(model: Model) -> (Model, Vec<Effect>) {
    match model.playing.first() {
        Some(_) => paused(model),
        None => led(
            match left(&model) {
                0 => act(model, "at 1"),
                _ => (model, Vec::new()),
            },
            effect(|app, _| {
                let ticking = Rc::clone(app);
                let tick = Closure::<dyn FnMut()>::new(move || send(&ticking, advance));
                let handle = app
                    .window
                    .set_interval_with_callback_and_timeout_and_arguments_0(
                        tick.as_ref().unchecked_ref(),
                        125,
                    )
                    .unwrap();
                tick.forget();
                send(app, move |model| {
                    (
                        Model {
                            playing: vec![handle],
                            ..model
                        },
                        vec![effect(lit)],
                    )
                });
            }),
        ),
    }
}

fn clicked(app: &Rc<App>, event: &MouseEvent) {
    match aimed(event) {
        Some(target) => match (
            target.closest(".ticks, select, input").unwrap(),
            target.closest(".play").unwrap(),
        ) {
            (Some(_), _) => (),
            (None, Some(_)) => send(app, play),
            (None, None) => follow(app, path(app, &target)),
        },
        None => (),
    }
}

fn refit(app: &Rc<App>, event: &MouseEvent) {
    match aimed(event) {
        Some(target) => match (
            target.closest("button").unwrap(),
            target.closest(".stage").unwrap(),
        ) {
            (None, Some(_)) => send(app, refitted),
            _ => (),
        },
        None => (),
    }
}

fn chose(app: &Rc<App>, event: &Event) {
    match aimed(event) {
        Some(target) => match target.dyn_ref::<HtmlSelectElement>() {
            Some(select) => offspring(select)
                .into_iter()
                .zip(0..)
                .filter(|(_, index)| *index == select.selected_index())
                .for_each(|(option, _)| follow(app, path(app, &option))),
            None => (),
        },
        None => (),
    }
}

fn typed(app: &Rc<App>, event: &Event) {
    match aimed(event) {
        Some(target) => match target.dyn_ref::<HtmlInputElement>() {
            Some(input) => {
                let text = input.value();
                send(app, move |model| {
                    (
                        Model {
                            typing: Vec::new(),
                            ..model
                        },
                        vec![effect(move |app, _| {
                            model
                                .typing
                                .iter()
                                .for_each(|handle| app.window.clear_timeout_with_handle(*handle));
                            timed(
                                app,
                                160,
                                move |model| {
                                    act(
                                        Model {
                                            typing: Vec::new(),
                                            ..model
                                        },
                                        &format!("q {text}"),
                                    )
                                },
                                |model, typing| Model { typing, ..model },
                            );
                        })],
                    )
                });
            }
            None => (),
        },
        None => (),
    }
}

fn keyed(app: &Rc<App>, event: &KeyboardEvent) {
    match (
        match aimed(event) {
            Some(target) => target.tag_name(),
            None => String::new(),
        }
        .as_str(),
        event.key().as_str(),
    ) {
        ("INPUT" | "SELECT", _) => (),
        (_, "ArrowLeft") => send(app, |model| act(model, "step -1")),
        (_, "ArrowRight") => send(app, |model| act(model, "step 1")),
        (_, "Escape") => send(app, |model| {
            match (
                format!("focus {}", model.state.focus).as_str(),
                model.state.hood,
            ) {
                ("focus ", false) => (model, Vec::new()),
                ("focus ", true) => act(model, "hood"),
                (close, _) => act(model, close),
            }
        }),
        _ => (),
    }
}

fn barred(app: &App, then: impl FnOnce(&Element)) {
    match app.document.query_selector(".ticks").unwrap() {
        Some(ticks) => then(&ticks),
        None => (),
    }
}

fn runs(ticks: &Element) -> (usize, usize, Vec<Element>) {
    let all: Vec<Element> = offspring(ticks)
        .into_iter()
        .filter(|tick| !tick.class_list().contains("leaving"))
        .collect();
    (
        all.len()
            .min(usize::try_from(ticks.client_width() / 16).unwrap().max(1)),
        all.len(),
        all,
    )
}

fn thinned(ticks: &Element) {
    let (shown, total, all) = runs(ticks);
    report(attribute(
        ticks,
        "data-run",
        if shown < total { "thin" } else { "" },
    ));
    all.iter().enumerate().for_each(|(at, tick)| {
        report(attribute(
            tick,
            "data-run",
            if (at + 1) * shown / total == at * shown / total {
                "within"
            } else {
                ""
            },
        ));
    });
}

fn sought(app: &Rc<App>, ticks: &Element, x: f64) {
    let around = ticks.get_bounding_client_rect();
    let (shown, total, _) = runs(ticks);
    let part = camera::clamp(0.0, 1.0, (x - around.left()) / around.width().max(1.0))
        * real(shown)
        + if shown < total { 0.5 } else { 0.0 };
    let at = (match (1..=shown).find(|run| real(*run) >= part) {
        Some(run) => run,
        None => shown,
    } * total)
        .div_ceil(shown.max(1));
    send(app, move |model| act(model, &format!("at {at}")));
}

fn pressed(app: &Rc<App>, event: &PointerEvent) {
    match aimed(event) {
        Some(target) => match (
            target.closest(".ticks").unwrap(),
            target.closest("button").unwrap(),
            target.closest(".stage").unwrap(),
        ) {
            (Some(ticks), ..) => {
                let pointer = event.pointer_id();
                send(app, move |model| {
                    (
                        Model {
                            scrubbing: vec![pointer],
                            ..model
                        },
                        Vec::new(),
                    )
                });
                sought(app, &ticks, f64::from(event.client_x()));
                report(ticks.set_pointer_capture(pointer));
            }
            (None, mark, Some(stage)) => {
                let (x, y, pointer) = (
                    f64::from(event.client_x()),
                    f64::from(event.client_y()),
                    event.pointer_id(),
                );
                let slack = match mark {
                    Some(_) => SLOP,
                    None => {
                        report(stage.set_pointer_capture(pointer));
                        0.0
                    }
                };
                let around = stage.get_bounding_client_rect();
                let finger = Finger {
                    x,
                    y,
                    left: around.left(),
                    top: around.top(),
                    far: far(&stage),
                };
                let first = event.is_primary();
                send(app, move |model| {
                    let fingers: BTreeMap<i32, Finger> = model
                        .fingers
                        .iter()
                        .filter(|_| !first)
                        .map(|(id, at)| (*id, *at))
                        .chain([(pointer, finger)])
                        .collect();
                    (
                        Model {
                            drag: model
                                .camera
                                .iter()
                                .filter(|_| fingers.len() == 1)
                                .map(|camera| Drag {
                                    start: *camera,
                                    x,
                                    y,
                                    slack,
                                    stage: stage.clone(),
                                    pointer,
                                })
                                .collect(),
                            fingers,
                            travel: 0.0,
                            ..model
                        },
                        Vec::new(),
                    )
                });
            }
            _ => (),
        },
        None => (),
    }
}

fn moved(app: &Rc<App>, event: &PointerEvent) {
    let (x, y, pointer) = (
        f64::from(event.client_x()),
        f64::from(event.client_y()),
        event.pointer_id(),
    );
    send(app, move |model| {
        let fingers: BTreeMap<i32, Finger> = model
            .fingers
            .iter()
            .map(|(id, at)| {
                (
                    *id,
                    if *id == pointer {
                        Finger { x, y, ..*at }
                    } else {
                        *at
                    },
                )
            })
            .collect();
        match (
            model.scrubbing.first(),
            model.camera.first(),
            model
                .fingers
                .values()
                .zip(fingers.values())
                .map(|(was, now)| (*was, *now))
                .collect::<Vec<(Finger, Finger)>>()
                .as_slice(),
            model.drag.first(),
        ) {
            (Some(_), ..) => (
                model,
                vec![effect(move |app, _| {
                    barred(app, |ticks| sought(app, ticks, x));
                })],
            ),
            (None, Some(camera), [(a, c), (b, d)], _) => {
                let between = ((c.x + d.x) / 2.0, (c.y + d.y) / 2.0);
                (
                    Model {
                        camera: vec![camera::zoomed(
                            camera::panned(
                                *camera,
                                between.0 - (a.x + b.x) / 2.0,
                                between.1 - (a.y + b.y) / 2.0,
                            ),
                            (between.0 - c.left, between.1 - c.top),
                            camera::clamp(
                                c.far.min(camera.s),
                                camera::NEAR,
                                camera.s * (c.x - d.x).hypot(c.y - d.y)
                                    / (a.x - b.x).hypot(a.y - b.y).max(1.0),
                            ),
                        )],
                        fingers,
                        travel: SLOP,
                        ..model
                    },
                    vec![effect(frame)],
                )
            }
            (None, _, _, Some(drag)) => {
                let travel = model.travel.max((x - drag.x).hypot(y - drag.y));
                let effects: Vec<Effect> =
                    match (model.travel >= drag.slack, travel >= drag.slack) {
                        (_, false) => Vec::new(),
                        (true, true) => vec![effect(frame)],
                        (false, true) => {
                            let (stage, pointer) = (drag.stage.clone(), drag.pointer);
                            vec![
                                effect(move |_, _| report(stage.set_pointer_capture(pointer))),
                                effect(frame),
                            ]
                        }
                    };
                (
                    Model {
                        camera: match effects.first() {
                            Some(_) => {
                                vec![camera::panned(drag.start, x - drag.x, y - drag.y)]
                            }
                            None => model.camera.clone(),
                        },
                        fingers,
                        travel,
                        ..model
                    },
                    effects,
                )
            }
            (None, _, _, None) => (Model { fingers, ..model }, Vec::new()),
        }
    });
}

fn released(app: &Rc<App>, event: &PointerEvent) {
    let pointer = event.pointer_id();
    timed(
        app,
        0,
        |model| {
            (
                Model {
                    travel: 0.0,
                    ..model
                },
                Vec::new(),
            )
        },
        |model, _| model,
    );
    send(app, move |model| {
        (
            Model {
                scrubbing: Vec::new(),
                drag: Vec::new(),
                fingers: model
                    .fingers
                    .iter()
                    .filter(|(id, _)| **id != pointer)
                    .map(|(id, at)| (*id, *at))
                    .collect(),
                ..model
            },
            Vec::new(),
        )
    });
}

fn wheeled(app: &Rc<App>, event: &WheelEvent) {
    match aimed(event) {
        Some(target) => match target.closest(".stage").unwrap() {
            Some(stage) => {
                event.prevent_default();
                let around = stage.get_bounding_client_rect();
                let pointer = (
                    f64::from(event.client_x()) - around.left(),
                    f64::from(event.client_y()) - around.top(),
                );
                let lines = if event.delta_mode() == 1 { 16.0 } else { 1.0 };
                let (across, down) = (event.delta_x() * lines, event.delta_y() * lines);
                let pinched = event.ctrl_key();
                let far = far(&stage);
                send(app, move |model| match model.camera.first() {
                    Some(at) => (
                        Model {
                            camera: vec![if pinched {
                                camera::zoomed(
                                    *at,
                                    pointer,
                                    camera::clamp(
                                        far.min(at.s),
                                        camera::NEAR,
                                        at.s * (-camera::clamp(-60.0, 60.0, down) * 0.01).exp(),
                                    ),
                                )
                            } else {
                                camera::panned(*at, -across, -down)
                            }],
                            ..model
                        },
                        vec![effect(frame)],
                    ),
                    None => (model, Vec::new()),
                });
            }
            None => (),
        },
        None => (),
    }
}

fn hovered(app: &Rc<App>, event: &PointerEvent) {
    let slots = match aimed(event) {
        Some(target) => path(app, &target),
        None => Vec::new(),
    };
    send(app, move |model| {
        (
            model,
            vec![effect(move |app, next| {
                readout(
                    app,
                    match (
                        trail(&next.last, &slots)
                            .into_iter()
                            .find(|item| match item.probe.as_str() {
                                "" => false,
                                _ => true,
                            }),
                        next.held.get(&chosen(&next.stores, &next.state)),
                    ) {
                        (Some(item), Some(held)) => {
                            match probe(&held.world, &next.state, &item.probe) {
                                Ok(marks) => format!("if pressed: {}", summary(&marks)),
                                Err(e) => e,
                            }
                        }
                        _ => String::new(),
                    },
                );
            })],
        )
    });
}

fn popped(app: &Rc<App>, _: &Event) {
    let search = app.window.location().search().unwrap();
    send(app, move |model| {
        shown(
            Model {
                state: State::parse(&search),
                ..model
            },
            &model.state.clone(),
        )
    });
}

fn on<E: JsCast + 'static>(
    app: Rc<App>,
    target: &EventTarget,
    name: &str,
    handle: impl Fn(&Rc<App>, &E) + 'static,
) {
    let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        match event.dyn_ref::<E>() {
            Some(event) => handle(&app, event),
            None => (),
        }
    });
    let options = AddEventListenerOptions::new();
    options.set_passive(false);
    report(
        target.add_event_listener_with_callback_and_add_event_listener_options(
            name,
            closure.as_ref().unchecked_ref(),
            &options,
        ),
    );
    closure.forget();
}

async fn begin(pages: &'static [Surface]) -> Done {
    let window = web_sys::window().ok_or_else(|| told("no window"))?;
    let document = window.document().ok_or_else(|| told("no document"))?;
    let root = document
        .get_element_by_id("app")
        .ok_or_else(|| told("the page has no element app"))?;
    let stores: Vec<String> = String::from_utf8_lossy(&fetched(&window, "stores").await?)
        .lines()
        .map(str::to_owned)
        .collect();
    let renders = renders(&match fetched(&window, "renders").await {
        Ok(bytes) => std::io::BufRead::lines(bytes.as_slice())
            .map(|line| line.unwrap())
            .collect::<Vec<String>>(),
        Err(e) => {
            report(Err(e));
            Vec::new()
        }
    });
    let motion = match window
        .match_media("(prefers-reduced-motion: reduce)")
        .unwrap()
    {
        Some(query) if query.matches() => 0,
        _ => 1,
    };
    let state = State::parse(&window.location().search()?);
    let (events, heard) = unbounded::<Step>();
    let app = Rc::new(App {
        window,
        document,
        root,
        events,
    });
    on::<MouseEvent>(Rc::clone(&app), &app.document, "click", clicked);
    on::<MouseEvent>(Rc::clone(&app), &app.document, "dblclick", refit);
    on::<Event>(Rc::clone(&app), &app.document, "change", chose);
    on::<Event>(Rc::clone(&app), &app.document, "input", typed);
    on::<KeyboardEvent>(Rc::clone(&app), &app.document, "keydown", keyed);
    on::<PointerEvent>(Rc::clone(&app), &app.document, "pointerdown", pressed);
    on::<PointerEvent>(Rc::clone(&app), &app.document, "pointermove", moved);
    on::<PointerEvent>(Rc::clone(&app), &app.document, "pointerup", released);
    on::<PointerEvent>(Rc::clone(&app), &app.document, "pointercancel", released);
    on::<PointerEvent>(Rc::clone(&app), &app.document, "pointerover", hovered);
    on::<WheelEvent>(Rc::clone(&app), &app.document, "wheel", wheeled);
    on::<Event>(Rc::clone(&app), &app.window, "popstate", popped);
    on::<Event>(Rc::clone(&app), &app.window, "resize", |app, _| {
        send(app, |model| {
            led(
                if model.camera == model.fitted {
                    (
                        Model {
                            camera: Vec::new(),
                            ..model
                        },
                        vec![effect(frame)],
                    )
                } else {
                    (model, Vec::new())
                },
                effect(|app, _| barred(app, thinned)),
            )
        });
    });
    send(&app, enter);
    spawn_local(async move {
        drop(
            heard
                .fold(
                    Model {
                        stores,
                        renders,
                        pages,
                        motion,
                        held: BTreeMap::new(),
                        state,
                        last: Vec::new(),
                        camera: Vec::new(),
                        fitted: Vec::new(),
                        scale: Vec::new(),
                        drag: Vec::new(),
                        fingers: BTreeMap::new(),
                        travel: 0.0,
                        scrubbing: Vec::new(),
                        playing: Vec::new(),
                        typing: Vec::new(),
                        settling: Vec::new(),
                        feed: Vec::new(),
                    },
                    |model, step| {
                        let (next, effects) = step(model);
                        effects
                            .into_iter()
                            .for_each(|effect| effect(&app, &next));
                        std::future::ready(next)
                    },
                )
                .await,
        );
    });
    Ok(())
}

pub fn run(pages: &'static [Surface]) {
    spawn_local(async move {
        report(begin(pages).await);
    });
}

#[wasm_bindgen]
pub fn start() {
    run(&[]);
}
