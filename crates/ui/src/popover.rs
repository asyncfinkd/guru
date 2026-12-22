use leptos::{html, portal::Portal, prelude::*};

#[cfg(any(target_arch = "wasm32", test))]
const GAP: f64 = 8.0;
#[cfg(any(target_arch = "wasm32", test))]
const EDGE: f64 = 8.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopoverAlign {
    #[default]
    Start,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    top: f64,
    left: f64,
    max_height: f64,
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy)]
struct AnchorRect {
    top: f64,
    bottom: f64,
    left: f64,
    right: f64,
}

#[cfg(any(target_arch = "wasm32", test))]
fn place(
    anchor: AnchorRect,
    panel: (f64, f64),
    viewport: (f64, f64),
    align: PopoverAlign,
) -> Place {
    let (width, height) = panel;
    let (vw, vh) = viewport;
    let below = vh - anchor.bottom - GAP - EDGE;
    let above = anchor.top - GAP - EDGE;
    let up = height > below && above > below;
    let max_height = (if up { above } else { below }).max(120.0);
    let top = if up {
        (anchor.top - GAP - height.min(max_height)).max(EDGE)
    } else {
        anchor.bottom + GAP
    };
    let wanted = match align {
        PopoverAlign::Start => anchor.left,
        PopoverAlign::End => anchor.right - width,
    };
    let left = wanted.max(EDGE).min((vw - width - EDGE).max(EDGE));
    Place {
        top,
        left,
        max_height,
    }
}

/// Floating panel for the same button-anchored React popover. Its fixed panel
/// is portalled to the body, measured and clamped to the viewport, and closes
/// on outside mousedown or Escape. Native anchor focus is preserved.
#[component]
pub fn Popover(
    anchor: NodeRef<html::Button>,
    #[prop(into)] open: Signal<bool>,
    on_close: Callback<()>,
    #[prop(optional)] align: PopoverAlign,
    #[prop(optional, into)] class_name: TextProp,
    #[prop(optional_no_strip)] id: Option<String>,
    #[prop(optional_no_strip)] role: Option<String>,
    #[prop(optional_no_strip)] aria_label: Option<String>,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <Show when=move || open.get()>
            <PopoverPanel clone:children anchor=anchor on_close=on_close align=align class_name=class_name.clone() id=id.clone() role=role.clone() aria_label=aria_label.clone()>
                {children()}
            </PopoverPanel>
        </Show>
    }
}

#[component]
fn PopoverPanel(
    anchor: NodeRef<html::Button>,
    on_close: Callback<()>,
    align: PopoverAlign,
    class_name: TextProp,
    id: Option<String>,
    role: Option<String>,
    aria_label: Option<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let panel = NodeRef::<html::Div>::new();
    let position = RwSignal::new(None::<Place>);
    install(anchor, panel, position, align, on_close);
    view! {
        <Portal>
            {{ let class_name = class_name.clone(); view! { <div
                node_ref=panel
                id=id.clone()
                role=role.clone()
                aria-label=aria_label.clone()
                style=move || match position.get() {
                    Some(place) => format!("position:fixed;top:{}px;left:{}px;max-height:{}px;visibility:visible", place.top, place.left, place.max_height),
                    None => "position:fixed;top:0;left:0;visibility:hidden".to_owned(),
                }
                class=move || format!("z-50 overflow-y-auto rounded-xl border border-line bg-surface p-3 text-left shadow-lg {}", class_name.get())
            >
                {children()}
            </div> } }}
        </Portal>
    }
}

#[cfg(target_arch = "wasm32")]
fn install(
    anchor: NodeRef<html::Button>,
    panel: NodeRef<html::Div>,
    position: RwSignal<Option<Place>>,
    align: PopoverAlign,
    on_close: Callback<()>,
) {
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{Event, EventTarget, KeyboardEvent, Node, ResizeObserver};

    struct Listener {
        target: EventTarget,
        event: &'static str,
        capture: bool,
        callback: Closure<dyn FnMut(Event)>,
    }
    impl Listener {
        fn new(
            target: EventTarget,
            event: &'static str,
            capture: bool,
            action: impl FnMut(Event) + 'static,
        ) -> Option<Self> {
            let callback = Closure::wrap(Box::new(action) as Box<dyn FnMut(Event)>);
            target
                .add_event_listener_with_callback_and_bool(
                    event,
                    callback.as_ref().unchecked_ref(),
                    capture,
                )
                .ok()?;
            Some(Self {
                target,
                event,
                capture,
                callback,
            })
        }
    }
    impl Drop for Listener {
        fn drop(&mut self) {
            let _ = self.target.remove_event_listener_with_callback_and_bool(
                self.event,
                self.callback.as_ref().unchecked_ref(),
                self.capture,
            );
        }
    }
    struct Observer {
        observer: ResizeObserver,
        _callback: Closure<dyn FnMut(js_sys::Array, ResizeObserver)>,
    }
    impl Drop for Observer {
        fn drop(&mut self) {
            self.observer.disconnect();
        }
    }

    let measure = move || {
        let Some(anchor) = anchor.get_untracked() else {
            return;
        };
        let Some(panel) = panel.get_untracked() else {
            return;
        };
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(root) = window.document().and_then(|doc| doc.document_element()) else {
            return;
        };
        let rect = anchor.get_bounding_client_rect();
        let viewport_height = window
            .inner_height()
            .ok()
            .and_then(|height| height.as_f64())
            .unwrap_or_default();
        let next = place(
            AnchorRect {
                top: rect.top(),
                bottom: rect.bottom(),
                left: rect.left(),
                right: rect.right(),
            },
            (
                f64::from(panel.offset_width()),
                f64::from(panel.scroll_height()),
            ),
            (f64::from(root.client_width()), viewport_height),
            align,
        );
        if position.get_untracked() != Some(next) {
            position.set(Some(next));
        }
    };
    let listeners = StoredValue::new_local(Vec::<Listener>::new());
    let observer = StoredValue::new_local(None::<Observer>);
    Effect::new(move |_| {
        listeners.set_value(Vec::new());
        observer.set_value(None);
        if anchor.get().is_none() {
            return;
        }
        let Some(panel_node) = panel.get() else {
            return;
        };
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        measure();
        let down = Listener::new(document.clone().into(), "mousedown", false, move |event| {
            let Some(target) = event
                .target()
                .and_then(|target| target.dyn_into::<Node>().ok())
            else {
                return;
            };
            let in_panel = panel
                .get_untracked()
                .is_some_and(|panel| panel.contains(Some(&target)));
            let in_anchor = anchor
                .get_untracked()
                .is_some_and(|anchor| anchor.contains(Some(&target)));
            if !in_panel && !in_anchor {
                on_close.run(());
            }
        });
        let key = Listener::new(document.into(), "keydown", false, move |event| {
            if event
                .dyn_ref::<KeyboardEvent>()
                .is_some_and(|event| event.key() == "Escape")
            {
                on_close.run(());
            }
        });
        let scroll = Listener::new(window.clone().into(), "scroll", true, move |_| measure());
        let resize = Listener::new(window.into(), "resize", false, move |_| measure());
        listeners.set_value([down, key, scroll, resize].into_iter().flatten().collect());
        let callback = Closure::wrap(
            Box::new(move |_: js_sys::Array, _: ResizeObserver| measure())
                as Box<dyn FnMut(js_sys::Array, ResizeObserver)>,
        );
        if let Ok(resize_observer) = ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            let children = panel_node.children();
            for i in 0..children.length() {
                if let Some(child) = children.item(i) {
                    resize_observer.observe(&child);
                }
            }
            resize_observer.observe(&panel_node);
            observer.set_value(Some(Observer {
                observer: resize_observer,
                _callback: callback,
            }));
        }
    });
    on_cleanup(move || {
        listeners.set_value(Vec::new());
        observer.set_value(None);
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn install(
    _anchor: NodeRef<html::Button>,
    _panel: NodeRef<html::Div>,
    _position: RwSignal<Option<Place>>,
    _align: PopoverAlign,
    _on_close: Callback<()>,
) {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_below_or_above_and_clamps_to_viewport() {
        let anchor = AnchorRect {
            top: 100.0,
            bottom: 140.0,
            left: 320.0,
            right: 360.0,
        };
        assert_eq!(
            place(anchor, (180.0, 100.0), (390.0, 844.0), PopoverAlign::Start),
            Place {
                top: 148.0,
                left: 202.0,
                max_height: 688.0
            }
        );
        let anchor = AnchorRect {
            top: 700.0,
            bottom: 740.0,
            left: 30.0,
            right: 70.0,
        };
        assert_eq!(
            place(anchor, (200.0, 300.0), (390.0, 844.0), PopoverAlign::End),
            Place {
                top: 392.0,
                left: 8.0,
                max_height: 684.0
            }
        );
    }
}
