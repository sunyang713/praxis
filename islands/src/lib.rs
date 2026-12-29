use praxis_scene::camera::{self, Camera};
use praxis_scene::{
    Item, Render, Scene, State, World, acted, encode, item, opening, probe, real, renders, scene,
    summary, world,
};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AddEventListenerOptions, Document, Element, Event, EventSource, EventTarget, HtmlElement,
    HtmlInputElement, HtmlOptionElement, HtmlSelectElement, KeyboardEvent, MessageEvent,
    MouseEvent, NodeList, PointerEvent, Response, WheelEvent, Window,
};

const SVG: &str = "http://www.w3.org/2000/svg";

type Done = Result<(), JsValue>;

type Hit = (Option<String>, String);

#[derive(Clone, Copy)]
enum Entry {
    Push,
    Replace,
}

struct Held {
    world: Rc<World>,
    stream: Vec<u8>,
    file: String,
}

struct App {
    window: Window,
    document: Document,
    root: Element,
    stores: Vec<String>,
    renders: BTreeMap<String, Render>,
    still: bool,
    held: RefCell<BTreeMap<String, Held>>,
    state: RefCell<State>,
    last: RefCell<Vec<Item>>,
    camera: Cell<Option<Camera>>,
    drag: Cell<Option<(Camera, f64, f64)>>,
    scrubbing: Cell<bool>,
    playing: Cell<Option<i32>>,
    typing: Cell<Option<i32>>,
    settling: Cell<Option<i32>>,
    feed: RefCell<Option<EventSource>>,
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

fn sync(
    app: &App,
    parent: &Element,
    old: &[Item],
    new: &[Item],
    clock: u32,
    entered: &RefCell<Vec<Element>>,
) -> Done {
    if old == new {
        return Ok(());
    }
    let live: Vec<Element> = offspring(parent)
        .into_iter()
        .filter(|el| !el.class_list().contains("leaving"))
        .collect();
    let known: BTreeMap<String, &Element> = live
        .iter()
        .filter_map(|el| el.get_attribute("data-slot").map(|slot| (slot, el)))
        .collect();
    let before: BTreeMap<String, &Item> = old
        .iter()
        .enumerate()
        .map(|(index, item)| (named(item, index), item))
        .collect();
    let kept = new
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let slot = named(item, index);
            let (el, was) = match known.get(&slot) {
                Some(el) => ((*el).clone(), before.get(&slot).copied()),
                None => {
                    let made = match item.tag {
                        "svg" | "line" => app.document.create_element_ns(Some(SVG), item.tag),
                        tag => app.document.create_element(tag),
                    }?;
                    made.set_attribute("data-slot", &slot)?;
                    (made, None)
                }
            };
            if was != Some(item) {
                dress(app, &el, was, item)?;
                sync(
                    app,
                    &el,
                    was.map(|was| was.children.as_slice()).unwrap_or_default(),
                    &item.children,
                    clock,
                    entered,
                )?;
            }
            if !known.contains_key(&slot) && clock > 0 {
                el.class_list().add_1("entering")?;
                entered.borrow_mut().push(el.clone());
            }
            Ok(el)
        })
        .collect::<Result<Vec<Element>, JsValue>>()?;
    if live != kept {
        live.iter()
            .filter(|el| !kept.contains(el))
            .for_each(|el| leave(app, el, clock));
        kept.iter().rev().try_fold(
            None,
            |next: Option<Element>, el| -> Result<Option<Element>, JsValue> {
                if el.parent_element().as_ref() != Some(parent) || follower(el) != next {
                    parent.insert_before(
                        el,
                        next.as_ref().map(|next| -> &web_sys::Node { next }),
                    )?;
                }
                Ok(Some(el.clone()))
            },
        )?;
    }
    Ok(())
}

fn follower(el: &Element) -> Option<Element> {
    std::iter::successors(el.next_element_sibling(), |next| next.next_element_sibling())
        .find(|next| !next.class_list().contains("leaving"))
}

fn chosen(app: &App, state: &State) -> String {
    if state.store.is_empty() {
        app.stores.first().cloned().unwrap_or_default()
    } else {
        state.store.clone()
    }
}

fn current(app: &App) -> Option<Rc<World>> {
    let name = chosen(app, &app.state.borrow());
    app.held
        .borrow()
        .get(&name)
        .map(|held| Rc::clone(&held.world))
}

fn frame(app: &App) -> Done {
    let Some(plane) = app
        .document
        .query_selector(".surface:not(.leaving) > .stage > .plane")?
    else {
        app.camera.set(None);
        return Ok(());
    };
    let Some(stage) = plane.parent_element() else {
        return Ok(());
    };
    let room = (
        f64::from(stage.client_width()),
        f64::from(stage.client_height()),
    );
    let aimed = app
        .camera
        .get()
        .or_else(|| opening(&app.last.borrow(), room));
    app.camera.set(aimed);
    match (aimed, plane.dyn_ref::<HtmlElement>()) {
        (Some(aim), Some(plane)) => plane
            .style()
            .set_property("transform", &camera::transform(aim)),
        _ => Ok(()),
    }
}

fn lit(app: &App) -> Done {
    match app.document.query_selector(".play")? {
        Some(button) => button.set_attribute(
            "data-on",
            if app.playing.get().is_some() {
                "1"
            } else {
                "0"
            },
        ),
        None => Ok(()),
    }
}

fn draw(app: &App, from: Option<&State>) -> Done {
    let state = State {
        render: match app
            .renders
            .get(&encode(&chosen(app, &app.state.borrow())))
        {
            Some(render) => render.clone(),
            None => Render::default(),
        },
        ..app.state.borrow().clone()
    };
    let drawn = current(app)
        .ok_or_else(|| {
            format!(
                "the store {} is not loaded; the console has the cause",
                chosen(app, &state)
            )
        })
        .and_then(|world| scene(&world, &app.stores, &state, from))
        .unwrap_or_else(|e| Scene {
            title: "Praxis".to_owned(),
            root: item("main", "failed").with([
                item("h1", "").text("praxis wui could not draw the store"),
                item("pre", "").text(&e),
            ]),
            ..Scene::default()
        });
    let clock = if app.still { 0 } else { drawn.clock };
    app.document.set_title(&drawn.title);
    let entered = RefCell::new(Vec::new());
    let before = app.last.take();
    let now = vec![drawn.root];
    sync(app, &app.root, &before, &now, clock, &entered)?;
    drop(app.last.replace(now));
    app.root.client_height();
    entered
        .borrow()
        .iter()
        .try_for_each(|el: &Element| el.class_list().remove_1("entering"))?;
    each(&app.document.query_selector_all("[data-mark]")?)
        .iter()
        .try_for_each(|el| el.remove_attribute("data-mark"))?;
    app.root.client_height();
    drawn.marks.iter().try_for_each(|(key, mark)| {
        each(
            &app.document
                .query_selector_all(&format!("[data-key=\"{key}\"]"))?,
        )
        .iter()
        .try_for_each(|el| el.set_attribute("data-mark", mark))
    })?;
    frame(app)?;
    lit(app)
}

fn trail(app: &App, target: &Element) -> Vec<Hit> {
    let slots: Vec<String> =
        std::iter::successors(target.closest("[data-slot]").ok().flatten(), |el| {
            el.parent_element()
        })
        .take_while(|el| *el != app.root)
        .filter_map(|el| el.get_attribute("data-slot"))
        .collect();
    let last = app.last.borrow();
    slots
        .iter()
        .rev()
        .fold(
            (Vec::new(), Some(last.as_slice())),
            |(found, level): (Vec<Hit>, Option<&[Item]>), slot| {
                match level.and_then(|items| {
                    items
                        .iter()
                        .enumerate()
                        .find(|(index, item)| named(item, *index) == *slot)
                }) {
                    Some((_, item)) => (
                        std::iter::once((item.to.clone(), item.probe.clone()))
                            .chain(found)
                            .collect(),
                        Some(item.children.as_slice()),
                    ),
                    None => (found, None),
                }
            },
        )
        .0
}

fn aimed(event: &Event) -> Option<Element> {
    event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
}

fn addressed(app: &App, entry: Entry) -> Done {
    let url = format!("?{}", app.state.borrow());
    let history = app.window.history()?;
    match entry {
        Entry::Push => history.push_state_with_url(&JsValue::NULL, "", Some(&url)),
        Entry::Replace => history.replace_state_with_url(&JsValue::NULL, "", Some(&url)),
    }
}

fn arrived(app: &Rc<App>, store: &str, data: &str) -> Done {
    let (offset, hex) = data.split_once(' ').unwrap_or((data, ""));
    let more: Vec<u8> = (0..hex.len() / 2)
        .filter_map(|at| {
            hex.get(2 * at..2 * at + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect();
    let grown = app.held.borrow().get(store).and_then(|held| {
        offset
            .parse::<usize>()
            .ok()
            .filter(|offset| *offset <= held.stream.len())
            .and_then(|offset| more.get(held.stream.len() - offset..))
            .filter(|rest| !rest.is_empty())
            .map(|rest| {
                (
                    [held.stream.as_slice(), rest].concat(),
                    held.file.clone(),
                    held.world.whole.actions.len(),
                )
            })
    });
    let Some((stream, file, total)) = grown else {
        return Ok(());
    };
    let made = world(&stream, &file).map_err(|e| told(&e))?;
    drop(app.held.borrow_mut().insert(
        store.to_owned(),
        Held {
            world: Rc::new(made),
            stream,
            file,
        },
    ));
    let state = app.state.borrow().clone();
    if chosen(app, &state) == store {
        draw(
            app,
            Some(&State {
                at: Some(state.at.unwrap_or(total)),
                ..state.clone()
            }),
        )
    } else {
        Ok(())
    }
}

fn listen(app: &Rc<App>, name: &str) -> Done {
    if let Some(old) = app.feed.take() {
        old.close();
    }
    let after = app
        .held
        .borrow()
        .get(name)
        .map_or(0, |held| held.stream.len());
    let source = EventSource::new(&format!("events?store={}&after={after}", encode(name)))?;
    let (heard, store) = (Rc::clone(app), name.to_owned());
    let on = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
        report(arrived(
            &heard,
            &store,
            &event.data().as_string().unwrap_or_default(),
        ));
    });
    source.set_onmessage(Some(on.as_ref().unchecked_ref()));
    on.forget();
    drop(app.feed.replace(Some(source)));
    Ok(())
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

async fn enter(app: &Rc<App>) -> Done {
    let name = chosen(app, &app.state.borrow());
    let loaded = app.held.borrow().contains_key(&name);
    if !loaded {
        let stream = fetched(&app.window, &format!("{}.log", encode(&name))).await?;
        let file = String::from_utf8_lossy(
            &fetched(&app.window, &format!("{}.view", encode(&name))).await?,
        )
        .into_owned();
        let made = world(&stream, &file).map_err(|e| told(&e))?;
        drop(app.held.borrow_mut().insert(
            name.clone(),
            Held {
                world: Rc::new(made),
                stream,
                file,
            },
        ));
    }
    listen(app, &name)?;
    app.camera.set(None);
    draw(app, None)
}

fn shown(app: &Rc<App>, before: &State) -> Done {
    if let Some(readout) = app.document.query_selector(".readout")? {
        readout.set_text_content(None);
    }
    let moved = {
        let now = app.state.borrow();
        (&before.view, before.hood) != (&now.view, now.hood)
    };
    if moved {
        app.camera.set(None);
    }
    if chosen(app, before) == chosen(app, &app.state.borrow()) {
        draw(app, Some(before))
    } else {
        let entering = Rc::clone(app);
        spawn_local(async move {
            let entered = enter(&entering).await;
            if entered.is_err() {
                report(draw(&entering, None));
            }
            report(entered);
        });
        Ok(())
    }
}

fn go(app: &Rc<App>, to: &str, entry: Entry) -> Done {
    if let Some(handle) = app.settling.take() {
        app.window.clear_timeout_with_handle(handle);
        if matches!(entry, Entry::Push) {
            addressed(app, Entry::Replace)?;
        }
    }
    let before = app.state.replace(State::parse(to));
    match entry {
        Entry::Push => addressed(app, Entry::Push)?,
        Entry::Replace => {
            let settled = Rc::clone(app);
            app.settling.set(Some(later(app, 300, move || {
                settled.settling.set(None);
                report(addressed(&settled, Entry::Replace));
            })?));
        }
    }
    shown(app, &before)
}

fn act(app: &Rc<App>, what: &str, entry: Entry) -> Done {
    let state = app.state.borrow().clone();
    match current(app).map(|world| acted(&world, &state, what)) {
        Some(next) if next != state => go(app, &next.to_string(), entry),
        Some(_) | None => Ok(()),
    }
}

fn advance(app: &Rc<App>) -> Done {
    let ended = current(app).is_none_or(|world| {
        world.basis(&app.state.borrow()).count >= world.whole.actions.len()
    });
    if ended {
        if let Some(handle) = app.playing.take() {
            app.window.clear_interval_with_handle(handle);
        }
        lit(app)
    } else {
        act(app, "step 1", Entry::Replace)
    }
}

fn play(app: &Rc<App>) -> Done {
    match app.playing.take() {
        Some(handle) => app.window.clear_interval_with_handle(handle),
        None => {
            let ticking = Rc::clone(app);
            let tick = Closure::<dyn FnMut()>::new(move || report(advance(&ticking)));
            app.playing.set(Some(
                app.window
                    .set_interval_with_callback_and_timeout_and_arguments_0(
                        tick.as_ref().unchecked_ref(),
                        125,
                    )?,
            ));
            tick.forget();
            let ended = current(app).is_none_or(|world| {
                world.basis(&app.state.borrow()).count >= world.whole.actions.len()
            });
            if ended {
                act(app, "at 1", Entry::Replace)?;
            }
        }
    }
    lit(app)
}

fn clicked(app: &Rc<App>, event: &MouseEvent) -> Done {
    let Some(target) = aimed(event) else {
        return Ok(());
    };
    match (
        target.closest(".ticks, select, input")?,
        target.closest(".play")?,
    ) {
        (Some(_), _) => Ok(()),
        (None, Some(_)) => play(app),
        (None, None) => trail(app, &target)
            .into_iter()
            .find_map(|(to, _)| to)
            .map_or(Ok(()), |to| go(app, &to, Entry::Push)),
    }
}

fn refit(app: &Rc<App>, event: &MouseEvent) -> Done {
    let Some(target) = aimed(event) else {
        return Ok(());
    };
    if target.closest("button")?.is_none() && target.closest(".stage")?.is_some() {
        app.camera.set(None);
        frame(app)
    } else {
        Ok(())
    }
}

fn chose(app: &Rc<App>, event: &Event) -> Done {
    aimed(event)
        .and_then(|target| target.dyn_into::<HtmlSelectElement>().ok())
        .and_then(|select| {
            usize::try_from(select.selected_index())
                .ok()
                .and_then(|index| offspring(&select).into_iter().nth(index))
        })
        .and_then(|option| trail(app, &option).into_iter().find_map(|(to, _)| to))
        .map_or(Ok(()), |to| go(app, &to, Entry::Push))
}

fn typed(app: &Rc<App>, event: &Event) -> Done {
    let Some(input) = aimed(event).and_then(|target| target.dyn_into::<HtmlInputElement>().ok())
    else {
        return Ok(());
    };
    if let Some(handle) = app.typing.take() {
        app.window.clear_timeout_with_handle(handle);
    }
    let (asking, text) = (Rc::clone(app), input.value());
    app.typing.set(Some(later(app, 160, move || {
        asking.typing.set(None);
        report(act(&asking, &format!("q {text}"), Entry::Replace));
    })?));
    Ok(())
}

fn keyed(app: &Rc<App>, event: &KeyboardEvent) -> Done {
    let free = aimed(event)
        .is_none_or(|target| !["INPUT", "SELECT"].contains(&target.tag_name().as_str()));
    match (free, event.key().as_str()) {
        (true, "ArrowLeft") => act(app, "step -1", Entry::Replace),
        (true, "ArrowRight") => act(app, "step 1", Entry::Replace),
        _ => Ok(()),
    }
}

fn sought(app: &Rc<App>, ticks: &Element, event: &PointerEvent) -> Done {
    let around = ticks.get_bounding_client_rect();
    let total = offspring(ticks)
        .iter()
        .filter(|tick| !tick.class_list().contains("leaving"))
        .count();
    let part = camera::clamp(
        0.0,
        1.0,
        (f64::from(event.client_x()) - around.left()) / around.width().max(1.0),
    ) * real(total);
    let at = (1..=total).find(|at| real(*at) >= part).unwrap_or(total);
    act(app, &format!("at {at}"), Entry::Replace)
}

fn pressed(app: &Rc<App>, event: &PointerEvent) -> Done {
    let Some(target) = aimed(event) else {
        return Ok(());
    };
    match (
        target.closest(".ticks")?,
        target.closest("button")?,
        target.closest(".stage")?,
    ) {
        (Some(ticks), ..) => {
            app.scrubbing.set(true);
            sought(app, &ticks, event)
                .and_then(|()| ticks.set_pointer_capture(event.pointer_id()))
        }
        (None, None, Some(stage)) => {
            app.drag.set(app.camera.get().map(|camera| {
                (
                    camera,
                    f64::from(event.client_x()),
                    f64::from(event.client_y()),
                )
            }));
            stage.set_pointer_capture(event.pointer_id())
        }
        _ => Ok(()),
    }
}

fn moved(app: &Rc<App>, event: &PointerEvent) -> Done {
    match (
        app.scrubbing.get(),
        app.drag.get(),
        app.document.query_selector(".ticks")?,
    ) {
        (true, _, Some(ticks)) => sought(app, &ticks, event),
        (false, Some((start, x, y)), _) => {
            app.camera.set(Some(camera::panned(
                start,
                f64::from(event.client_x()) - x,
                f64::from(event.client_y()) - y,
            )));
            frame(app)
        }
        _ => Ok(()),
    }
}

fn released(app: &Rc<App>, _: &PointerEvent) -> Done {
    app.scrubbing.set(false);
    app.drag.set(None);
    Ok(())
}

fn wheeled(app: &Rc<App>, event: &WheelEvent) -> Done {
    let stage = aimed(event)
        .map(|target| target.closest(".stage"))
        .transpose()?
        .flatten();
    match (stage, app.camera.get()) {
        (Some(stage), Some(at)) => {
            event.prevent_default();
            let around = stage.get_bounding_client_rect();
            let pointer = (
                f64::from(event.client_x()) - around.left(),
                f64::from(event.client_y()) - around.top(),
            );
            let rate = if event.ctrl_key() || event.meta_key() {
                0.01
            } else {
                0.002
            };
            let turned = event.delta_y() * if event.delta_mode() == 1 { 16.0 } else { 1.0 };
            app.camera.set(Some(camera::zoomed(
                at,
                pointer,
                camera::clamp(
                    camera::FAR,
                    camera::NEAR,
                    at.s * (-camera::clamp(-60.0, 60.0, turned) * rate).exp(),
                ),
            )));
            frame(app)
        }
        _ => Ok(()),
    }
}

fn hovered(app: &Rc<App>, event: &PointerEvent) -> Done {
    let change = aimed(event).and_then(|target| {
        trail(app, &target)
            .into_iter()
            .map(|(_, probe)| probe)
            .find(|probe| !probe.is_empty())
    });
    let text = match (change, current(app)) {
        (Some(change), Some(world)) => probe(&world, &app.state.borrow(), &change)
            .map_or_else(|e| e, |marks| format!("if pressed: {}", summary(&marks))),
        _ => String::new(),
    };
    if let Some(readout) = app.document.query_selector(".readout")? {
        readout.set_text_content(Some(&text));
    }
    Ok(())
}

fn popped(app: &Rc<App>, _: &Event) -> Done {
    let before = app
        .state
        .replace(State::parse(&app.window.location().search()?));
    shown(app, &before)
}

fn on<E: JsCast + 'static>(
    app: &Rc<App>,
    target: &EventTarget,
    name: &str,
    handle: fn(&Rc<App>, &E) -> Done,
) -> Done {
    let heard = Rc::clone(app);
    let closure = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        if let Some(event) = event.dyn_ref::<E>() {
            report(handle(&heard, event));
        }
    });
    let options = AddEventListenerOptions::new();
    options.set_passive(false);
    target.add_event_listener_with_callback_and_add_event_listener_options(
        name,
        closure.as_ref().unchecked_ref(),
        &options,
    )?;
    closure.forget();
    Ok(())
}

async fn begin() -> Done {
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
    let still = window
        .match_media("(prefers-reduced-motion: reduce)")?
        .is_some_and(|query| query.matches());
    let state = State::parse(&window.location().search()?);
    let app = Rc::new(App {
        window,
        document,
        root,
        stores,
        renders,
        still,
        held: RefCell::default(),
        state: RefCell::new(state),
        last: RefCell::default(),
        camera: Cell::new(None),
        drag: Cell::new(None),
        scrubbing: Cell::new(false),
        playing: Cell::new(None),
        typing: Cell::new(None),
        settling: Cell::new(None),
        feed: RefCell::new(None),
    });
    on::<MouseEvent>(&app, &app.document, "click", clicked)?;
    on::<MouseEvent>(&app, &app.document, "dblclick", refit)?;
    on::<Event>(&app, &app.document, "change", chose)?;
    on::<Event>(&app, &app.document, "input", typed)?;
    on::<KeyboardEvent>(&app, &app.document, "keydown", keyed)?;
    on::<PointerEvent>(&app, &app.document, "pointerdown", pressed)?;
    on::<PointerEvent>(&app, &app.document, "pointermove", moved)?;
    on::<PointerEvent>(&app, &app.document, "pointerup", released)?;
    on::<PointerEvent>(&app, &app.document, "pointercancel", released)?;
    on::<PointerEvent>(&app, &app.document, "pointerover", hovered)?;
    on::<WheelEvent>(&app, &app.document, "wheel", wheeled)?;
    on::<Event>(&app, &app.window, "popstate", popped)?;
    let entered = enter(&app).await;
    if entered.is_err() {
        draw(&app, None)?;
    }
    entered
}

#[wasm_bindgen]
pub fn start() {
    spawn_local(async {
        report(begin().await);
    });
}
