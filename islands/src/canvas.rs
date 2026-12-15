use crate::camera::{self, Camera, FAR, NEAR};
use crate::dom::{
    Done, all, at_body, classed, closest, data, now, one, path, plain, report, room, span, walk,
};
use crate::graph::{
    Drag, Entry, Mode, Peek, Playing, State, appear, behind, fade, fly, follow, go, home, light,
    mode, pick, scrubbing, seek, show, spread, stage, step, stop, toggle, whole,
};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CustomEvent, Event, KeyboardEvent, MouseEvent, PointerEvent, Url, WheelEvent};

const ROWS: &str = ".inspector .row, .inspector .tree .twig[data-key]";

fn clicked(state: State, event: &MouseEvent) -> Done {
    let here = Url::new(&window().location().href()?)?;
    let link = closest(event, "a[href]")
        .and_then(|link| link.get_attribute("href"))
        .map(|href| {
            let within = href
                .trim_start_matches("../")
                .trim_start_matches("./")
                .trim_start_matches('/')
                .split('?')
                .next()
                .unwrap_or_default()
                .trim_end_matches('/')
                .to_owned();
            Url::new_with_base(&href, &here.href()).map(|url| (within, url))
        })
        .transpose()?
        .filter(|(within, url)| {
            (within.starts_with("claim/") || within.starts_with("log"))
                && ["store", "theme"]
                    .iter()
                    .all(|name| url.search_params().get(name) == here.search_params().get(name))
        });
    match (
        plain(event),
        closest(event, ".scrub .play"),
        closest(event, ".scrub [data-step]"),
        closest(event, ".tile"),
        link,
    ) {
        (_, Some(_), ..) => toggle(state),
        (_, None, Some(stepper), ..) => step(state, data(&stepper, "step").parse().unwrap_or(0.0)),
        (Some(_), None, None, Some(tile), _) if mode() == Mode::Log => {
            let set = tile.class_list().item(1).unwrap_or_default();
            event.prevent_default();
            state.pick.set(if state.pick.get_untracked() == set {
                String::new()
            } else {
                set
            });
            pick(state)
        }
        (Some(_), None, None, _, Some((within, url))) => {
            let at = url.search_params().get("at");
            event.prevent_default();
            match (mode(), within.as_str(), at, behind()) {
                (Mode::Log, "log", Some(at), _) => seek(state, &at),
                (_, _, at, shown) => {
                    if let (None, Some(shown)) = (at, shown) {
                        url.search_params().set("at", &shown);
                    }
                    stop(state)?;
                    spawn_local(go(
                        state,
                        format!("{}{}", url.pathname(), url.search()),
                        Entry::Push,
                    ));
                    Ok(())
                }
            }
        }
        _ => Ok(()),
    }
}

fn keyed(state: State, event: &KeyboardEvent) -> Done {
    let rows = || -> Result<Vec<web_sys::Element>, JsValue> {
        Ok(all(&crate::dom::body()?, ROWS)
            .into_iter()
            .filter(|row| {
                row.dyn_ref::<web_sys::HtmlElement>()
                    .is_some_and(|row| row.offset_parent().is_some())
            })
            .collect())
    };
    match (at_body(event), event.key().as_str()) {
        (Some(_), "ArrowLeft") => step(state, -1.0),
        (Some(_), "ArrowRight") => step(state, 1.0),
        (Some(_), "j") => {
            walk(&rows()?, crate::dom::Way::Down)?.map_or(Ok(()), |row| light(&data(&row, "key")))
        }
        (Some(_), "k") => {
            walk(&rows()?, crate::dom::Way::Up)?.map_or(Ok(()), |row| light(&data(&row, "key")))
        }
        (Some(_), "Enter") => rows()?
            .iter()
            .find(|row| row.class_list().contains("on"))
            .and_then(|row| row.get_attribute("href"))
            .map_or(Ok(()), |href| {
                stop(state)?;
                spawn_local(go(state, href, Entry::Push));
                Ok(())
            }),
        _ => Ok(()),
    }
}

fn hovered(state: State, event: &Event) -> Done {
    let (canvas, plane) = stage()?;
    let node = closest(event, ".node[data-key], .spot[data-key]");
    state
        .peek
        .set(closest(event, ".spot[data-peek]").map(|said| {
            let at = said.get_bounding_client_rect();
            let around = canvas.get_bounding_client_rect();
            Peek {
                text: data(&said, "peek"),
                left: camera::clamp(0.0, around.width() - 320.0, at.left() - around.left()),
                top: at.bottom() - around.top() + 6.0,
            }
        }));
    if let Some(closing) = state.closing.get_untracked() {
        closing.clear();
    }
    if let Some(bundle) = node
        .as_ref()
        .filter(|node| node.class_list().contains("bundle"))
    {
        state.spread.set(data(bundle, "key"));
    }
    let keys = spread(state, &plane)?;
    let key = node.as_ref().map(|node| data(node, "key"));
    if !keys.is_empty() && key.as_ref().is_none_or(|key| !keys.contains(key)) {
        state.closing.set(
            set_timeout_with_handle(
                move || {
                    state.spread.set(String::new());
                    report(stage().and_then(|(_, plane)| spread(state, &plane).map(|_| ())));
                },
                Duration::from_millis(900),
            )
            .ok(),
        );
    }
    match (node, key, one(&plane, ".lines")) {
        (Some(node), Some(key), Some(wires)) => {
            let bundled = node.class_list().contains("bundle");
            wires.class_list().add_1("hovering")?;
            all(&wires, ".line").iter().try_for_each(|line| {
                let ends = [data(line, "a"), data(line, "b")];
                classed(
                    line,
                    "lit",
                    ends.iter()
                        .any(|end| {
                            if bundled {
                                keys.contains(end)
                            } else {
                                *end == key
                            }
                        })
                        .then_some(()),
                )
            })
        }
        _ => Ok(()),
    }
}

fn left(state: State, event: &Event) -> Done {
    let (_, plane) = stage()?;
    if closest(event, ".spot").is_some() {
        state.peek.set(None);
    }
    match (closest(event, ".node, .spot"), one(&plane, ".lines")) {
        (Some(_), Some(wires)) => wires.class_list().remove_1("hovering"),
        _ => Ok(()),
    }
}

fn wheeled(state: State, event: &WheelEvent) -> Done {
    let (canvas, plane) = stage()?;
    let at = state.camera.get_untracked();
    let (width, height) = room(&canvas);
    let unit = match event.delta_mode() {
        0 => 1.0,
        1 => 16.0,
        _ => height,
    };
    let around = canvas.get_bounding_client_rect();
    let pointer = (
        f64::from(event.client_x()) - around.left() - width / 2.0,
        f64::from(event.client_y()) - around.top() - height / 2.0,
    );
    event.prevent_default();
    state
        .flight
        .set(state.flight.get_untracked().wrapping_add(1));
    state.camera.set(if event.ctrl_key() {
        camera::zoomed(
            at,
            pointer,
            camera::clamp(
                (FAR / 2.0).min(whole(&canvas, &plane).s * 0.8),
                NEAR,
                at.s * (-camera::clamp(-25.0, 25.0, event.delta_y() * unit) * 0.01).exp(),
            ),
        )
    } else {
        Camera {
            x: at.x + event.delta_x() * unit / at.s,
            y: at.y + event.delta_y() * unit / at.s,
            s: at.s,
        }
    });
    Ok(())
}

fn pressed(state: State, event: &PointerEvent) -> Done {
    if closest(event, "a").is_none() {
        let (canvas, _) = stage()?;
        state
            .flight
            .set(state.flight.get_untracked().wrapping_add(1));
        state.drag.set(Some(Drag {
            start: state.camera.get_untracked(),
            x: f64::from(event.client_x()),
            y: f64::from(event.client_y()),
        }));
        canvas.set_pointer_capture(event.pointer_id())?;
    }
    Ok(())
}

fn begin(state: State) -> Done {
    let (canvas, plane) = stage()?;
    state.camera.set(home(&canvas, &plane));
    scrubbing(state)?;
    if mode() == Mode::Claim {
        all(&plane, ".node:not([data-focus])")
            .iter()
            .try_for_each(|node| appear(node, 150.0))?;
        one(&plane, ".lines").map_or(Ok(()), |lines| fade(&lines, 300.0))?;
        follow(&plane, now() + span(900.0) + 50.0);
    }
    drop(window_event_listener(ev::click, move |event| {
        report(clicked(state, &event));
    }));
    drop(window_event_listener(ev::keydown, move |event| {
        report(keyed(state, &event));
    }));
    drop(window_event_listener(ev::input, move |event| {
        if closest(&event, ".scrub input").is_some() {
            report(stop(state).and_then(|()| crate::graph::sync(state)));
        }
    }));
    drop(window_event_listener(ev::popstate, move |_| {
        report(stop(state).and_then(|()| {
            spawn_local(go(state, path()?, Entry::Replace));
            Ok(())
        }));
    }));
    drop(window_event_listener(ev::resize, move |_| {
        report(show(state.camera.get_untracked()));
    }));
    drop(window_event_listener(ev::pointerover, move |event| {
        if let Some(row) = closest(&event, ".inspector [data-key]") {
            report(light(&data(&row, "key")));
        }
    }));
    drop(window_event_listener(ev::pointerout, move |event| {
        if closest(&event, ".inspector [data-key]").is_some() {
            report(light(""));
        }
    }));
    drop(window_event_listener_untyped("praxis-go", move |event| {
        if let Some(href) = event
            .dyn_ref::<CustomEvent>()
            .and_then(|event| event.detail().as_string())
        {
            spawn_local(go(state, href, Entry::Push));
        }
    }));
    drop(window_event_listener_untyped("praxis-live", move |_| {
        if behind().is_none() {
            report(path().map(|here| spawn_local(go(state, here, Entry::Replace))));
        }
    }));
    Ok(())
}

#[island]
pub fn Canvas(children: Children) -> impl IntoView {
    let state = State {
        camera: RwSignal::new(Camera {
            x: 0.0,
            y: 0.0,
            s: 1.0,
        }),
        flight: RwSignal::new(0),
        peek: RwSignal::new(None),
        drag: RwSignal::new(None),
        pick: RwSignal::new(String::new()),
        spread: RwSignal::new(String::new()),
        closing: RwSignal::new(None),
        drawn: RwSignal::new(String::new()),
        drawing: RwSignal::new(String::new()),
        playing: RwSignal::new(Playing::Paused),
    };
    Effect::new(move |begun: Option<()>| {
        if begun.is_none() {
            report(begin(state));
        }
        report(show(state.camera.get()));
    });
    view! {
        <div
            class="canvas"
            on:pointerdown=move |event| report(pressed(state, &event))
            on:pointermove=move |event| {
                if let Some(drag) = state.drag.get_untracked() {
                    state
                        .camera
                        .set(
                            camera::panned(
                                drag.start,
                                f64::from(event.client_x()) - drag.x,
                                f64::from(event.client_y()) - drag.y,
                            ),
                        );
                }
            }
            on:lostpointercapture=move |_| state.drag.set(None)
            on:wheel=move |event| report(wheeled(state, &event))
            on:dblclick=move |event| {
                if closest(&event, "a").is_none() {
                    report(
                        stage().map(|(canvas, plane)| fly(state, &canvas, home(&canvas, &plane))),
                    );
                }
            }
            on:pointerover=move |event| report(hovered(state, &event))
            on:pointerout=move |event| report(left(state, &event))
        >
            {children()}
            <div
                class="peek"
                hidden=move || state.peek.with(Option::is_none)
                style:left=move || {
                    state.peek.with(|peek| peek.as_ref().map(|peek| format!("{}px", peek.left)))
                }
                style:top=move || {
                    state.peek.with(|peek| peek.as_ref().map(|peek| format!("{}px", peek.top)))
                }
            >
                {move || state.peek.with(|peek| peek.as_ref().map(|peek| peek.text.clone()))}
            </div>
        </div>
    }
}
