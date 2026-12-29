//! A field or block that appears or disappears on the user's own change: it fades while it opens
//! or closes, so what is below slides instead of jumping. The element is measured and its size
//! moved with a CSS transition (`[data-reveal]`), client-only; during SSR nothing happens. With
//! reduced motion (`--motion-reveal: 0ms`) it only shows and hides.

use leptos::html::Div;
use leptos::prelude::*;

/// Set once the user clicks, types or presses a key in a dialog: what changes before that (the
/// dialog opening, a choice list loading) is not animated. `DialogView` provides it.
#[derive(Clone, Copy)]
pub struct Touched(pub StoredValue<bool>);

/// Shows the element in `node` while `on_screen && open`, through `display`. It animates when
/// `open` changes while `on_screen` stays true; a change of `on_screen` (a wizard step) is
/// instant. The element's starting `display` is the caller's to render.
pub fn reveal(node: NodeRef<Div>, on_screen: Signal<bool>, open: Signal<bool>) {
    #[cfg(feature = "hydrate")]
    imp::reveal(node, on_screen, open);
    #[cfg(not(feature = "hydrate"))]
    let _ = (node, on_screen, open);
}

/// Shows `children` while `open`, mounted either way, opening and closing as [`reveal`] does.
#[component]
pub fn Reveal(open: Signal<bool>, children: Children) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let first = if open.get_untracked() { "" } else { "none" };
    reveal(node, Signal::stored(true), open);
    view! { <div class="reveal" node_ref=node style:display=first>{children()}</div> }
}

/// How long a closed pop-up stays in the page, fading: `--motion-pop`.
const POP_CLOSE: std::time::Duration = std::time::Duration::from_millis(200);

/// Whether a pop-up is in the page: while `open`, and [`POP_CLOSE`] longer so its closing can
/// show (it carries the class `closing` meanwhile).
pub fn lingering(open: RwSignal<bool>) -> Signal<bool> {
    let mounted = RwSignal::new(open.get_untracked());
    Effect::new(move |_| {
        if open.get() {
            mounted.set(true);
        } else if mounted.get_untracked() {
            set_timeout(
                move || {
                    // Reopened meanwhile, or gone with its dialog.
                    if open.try_get_untracked() == Some(false) {
                        let _ = mounted.try_set(false);
                    }
                },
                POP_CLOSE,
            );
        }
    });
    mounted.into()
}

#[cfg(feature = "hydrate")]
mod imp {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Duration;

    use leptos::html::Div;
    use leptos::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{CssStyleDeclaration, Element, HtmlElement};

    use super::Touched;

    /// The properties moved between the closed and the open element.
    const MOVED: [&str; 6] = [
        "height",
        "padding-top",
        "padding-bottom",
        "margin-top",
        "margin-bottom",
        "opacity",
    ];

    pub fn reveal(node: NodeRef<Div>, on_screen: Signal<bool>, open: Signal<bool>) {
        let touched = use_context::<Touched>();
        let before = StoredValue::new(None::<(bool, bool)>);
        // Counts the changes, so a frame or timer of an earlier one does nothing.
        let run = Rc::new(Cell::new(0u32));
        Effect::new(move |_| {
            let now = (on_screen.get(), open.get());
            let Some(div) = node.get() else { return };
            let was = before.get_value();
            if was == Some(now) {
                return;
            }
            before.set_value(Some(now));
            let el: HtmlElement = div.unchecked_into();
            let show = now.0 && now.1;
            run.set(run.get() + 1);
            let id = run.get();
            let user = touched.and_then(|t| t.0.try_get_value()).unwrap_or(false);
            let animate = user && matches!(was, Some((true, _))) && now.0 && duration(&el) > 0.0;
            if !animate {
                settle(&el, show);
                return;
            }
            // Where it is now, mid-way when the field was toggled twice quickly.
            let hidden = computed(&el).is_some_and(|c| value(&c, "display") == "none");
            let current = (!hidden).then(|| measure(&el));
            clear(&el);
            let _ = el.set_attribute("data-reveal", if show { "in" } else { "out" });
            let _ = el.style().remove_property("display");
            let run = run.clone();
            // After every field of this change is marked, and before the next paint.
            request_animation_frame(move || {
                if run.get() != id {
                    return;
                }
                let full = measure(&el);
                // Beside a field that stays, the row keeps its height: only the fade.
                let alone = !shares_row(&el);
                let shut = closed(&el);
                let (from, to) = if show {
                    (current.unwrap_or(shut), full)
                } else {
                    (current.unwrap_or_else(|| full.clone()), shut)
                };
                let props = if alone { &MOVED[..] } else { &MOVED[5..] };
                apply(&el, props, &from);
                // Flush the start so the next values transition from it.
                let _ = el.offset_height();
                let _ = el.set_attribute("data-run", "");
                apply(&el, props, &to);
                let wait = Duration::from_secs_f64(duration(&el));
                set_timeout(
                    move || {
                        if run.get() == id {
                            settle(&el, show);
                        }
                    },
                    wait,
                );
            });
        });
    }

    /// The end state, with no trace of the animation.
    fn settle(el: &HtmlElement, show: bool) {
        clear(el);
        let s = el.style();
        let _ = if show {
            s.remove_property("display").map(drop)
        } else {
            s.set_property("display", "none")
        };
    }

    fn clear(el: &HtmlElement) {
        let _ = el.remove_attribute("data-reveal");
        let _ = el.remove_attribute("data-run");
        let s = el.style();
        for p in MOVED {
            let _ = s.remove_property(p);
        }
    }

    fn computed(el: &Element) -> Option<CssStyleDeclaration> {
        window().get_computed_style(el).ok().flatten()
    }

    fn value(c: &CssStyleDeclaration, p: &str) -> String {
        c.get_property_value(p).unwrap_or_default()
    }

    /// `--motion-reveal` in seconds; 0 under reduced motion.
    fn duration(el: &Element) -> f64 {
        let text = computed(el).map(|c| value(&c, "--motion-reveal")).unwrap_or_default();
        super::seconds(&text)
    }

    /// The values of [`MOVED`] as the element is laid out now.
    fn measure(el: &HtmlElement) -> [String; 6] {
        let c = computed(el);
        MOVED.map(|p| match p {
            "height" => format!("{}px", el.offset_height()),
            _ => c.as_ref().map(|c| value(c, p)).unwrap_or_default(),
        })
    }

    /// The closed element: no size, and a negative top margin that takes back the gap its flex
    /// parent leaves before it. The wizard's grid has no row gap (a grid row can't be negative):
    /// there the space is the bottom margin, which closes with the rest.
    fn closed(el: &Element) -> [String; 6] {
        let gap = el
            .parent_element()
            .and_then(|p| computed(&p))
            .and_then(|c| value(&c, "row-gap").strip_suffix("px")?.parse::<f64>().ok())
            .unwrap_or(0.0);
        [
            "0px".into(),
            "0px".into(),
            "0px".into(),
            format!("{}px", -gap),
            "0px".into(),
            "0".into(),
        ]
    }

    fn apply(el: &HtmlElement, props: &[&str], values: &[String; 6]) {
        let s = el.style();
        for (p, v) in MOVED.iter().zip(values) {
            if props.contains(p) {
                let _ = s.set_property(p, v);
            }
        }
    }

    /// Whether a sibling that is not itself opening or closing is on the same line.
    fn shares_row(el: &HtmlElement) -> bool {
        let (top, bottom) = (el.offset_top(), el.offset_top() + el.offset_height());
        let beside = |other: &Element| {
            other.get_attribute("data-reveal").is_none()
                && other.dyn_ref::<HtmlElement>().is_some_and(|o| {
                    o.offset_height() > 0 && o.offset_top() < bottom && o.offset_top() + o.offset_height() > top
                })
        };
        let before = std::iter::successors(el.previous_element_sibling(), Element::previous_element_sibling);
        let after = std::iter::successors(el.next_element_sibling(), Element::next_element_sibling);
        before.chain(after).any(|o| beside(&o))
    }
}

/// A CSS time (`".22s"`, `"220ms"`) in seconds; 0 when empty or unreadable.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))] // used by the browser code and the test
fn seconds(css: &str) -> f64 {
    let css = css.trim();
    match css.strip_suffix("ms") {
        Some(ms) => ms.parse::<f64>().map(|v| v / 1000.0),
        None => css.strip_suffix('s').unwrap_or(css).parse(),
    }
    .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_times_in_seconds() {
        assert_eq!(seconds(" .22s"), 0.22);
        assert_eq!(seconds("220ms"), 0.22);
        assert_eq!(seconds("0ms"), 0.0, "reduced motion");
        assert_eq!(seconds(""), 0.0);
    }
}
