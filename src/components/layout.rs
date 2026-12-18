//! The frame of a signed-in page in the Mística / Cloud Portal layout: a blue top bar (menu
//! button, brand, project, write badge, region, user menu), a left sidebar with the dashboards'
//! panel groups, and the routed page beside it.

use leptos::html::Details;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::{A, Outlet};
use leptos_router::hooks::{use_location, use_navigate};

use super::nav;
use crate::api::{Logout, get_session_info, switch_project, switch_region};
use crate::components::dialog::{DialogHost, Dialogs, install_menu_dismissal};
use crate::components::mistica_icons::{self as mistica, MisticaIcon};
use crate::components::widgets::{ErrorBox, ErrorPage, RegionMenuRef};
use crate::i18n::{K, Lang, use_i18n};
use crate::model::{AppError, ErrorKind, SessionInfo, WriteMode, needs};
use crate::theme::{Theme, use_theme};

/// Makes `id` the session's project (header menu, Identity › Projects' *Set as
/// Active Project*) and reloads on the Project dashboard.
pub fn set_active_project(id: String) {
    spawn_local(async move {
        match switch_project(id).await {
            Ok(()) => hard_reload(Some("/project")),
            Err(e) if e.kind == ErrorKind::Unauthenticated => hard_reload(Some("/login")),
            Err(_) => {}
        }
    });
}

/// Full page load after changing project/region, so every cached resource
/// is re-fetched with the new scope.
pub fn hard_reload(to: Option<&str>) {
    #[cfg(feature = "hydrate")]
    {
        let loc = window().location();
        let _ = match to {
            Some(p) => loc.set_href(p),
            None => loc.reload(),
        };
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = to;
}

/// Closes the `<details>` menu behind `r` (after a pick), if it is still mounted.
fn close(r: NodeRef<Details>) {
    if let Some(d) = r.get_untracked() {
        d.set_open(false);
    }
}

/// The frame of every signed-in page, the parent route of the three dashboards (`app.rs`):
/// top bar with the project, write badge, region and user menus, the sidebar, the
/// session alerts (password expiry, region fallback), and the outlet. It provides the
/// [`Dialogs`], [`Jobs`](crate::components::jobs::Jobs) and table-state contexts, and gates the
/// outlet on the session's capabilities and roles, read from the session info so
/// the server renders the same page as the browser.
#[component]
pub fn Layout() -> impl IntoView {
    let i18n = use_i18n();
    let info = Resource::new(|| (), |_| get_session_info());
    let dialogs = Dialogs::provide();
    crate::components::jobs::Jobs::provide();
    crate::components::table::TableStates::provide();
    let location = use_location();
    let region_menu = NodeRef::<Details>::new();
    let other_regions = RwSignal::new(Vec::<String>::new());
    provide_context(RegionMenuRef {
        menu: region_menu,
        others: other_regions,
    });
    Effect::new(move |_| install_menu_dismissal());
    Effect::new(move |_| {
        if let Some(Ok(s)) = info.get() {
            dialogs.mode.set(s.write_mode);
            dialogs.caps.set(s.capabilities.clone());
            dialogs.prefs.set(s.prefs.clone());
            dialogs.project.set(s.project.id.clone());
            other_regions.set(s.regions.iter().filter(|r| **r != s.region).cloned().collect());
        }
    });
    // The sidebar: collapsed to a rail (wide screens, remembered in a cookie), or open as a
    // drawer (narrow screens, closed by any navigation).
    let collapsed = RwSignal::new(initial_sidebar_collapsed());
    let nav_open = RwSignal::new(false);
    Effect::new(move |_| {
        location.pathname.track();
        nav_open.set(false);
    });

    view! {
        <a class="skip-link" href="#main">"Skip to content"</a>
        <header class="topbar">
            <NavToggle collapsed=collapsed open=nav_open/>
            <a class="brand" href="/project">
                <BrandMark/>
                <span class="brand-name">"Telefónica"</span>
                <span class="brand-product">"Cloud Compute"</span>
            </a>
            <span class="spacer"></span>
            <Transition fallback=|| ()>
                {move || info.get().and_then(Result::ok).map(|s| view! {
                    <AdminSearchBox admin=needs::ADMIN.met(&s.capabilities)/>
                    <WriteBadge mode=s.write_mode/>
                    <ProjectMenu info=s.clone()/>
                    <RegionMenu info=s.clone() details=region_menu/>
                    <UserMenu info=s/>
                })}
            </Transition>
        </header>
        <div class="shell" class:nav-open=move || nav_open.get()>
        <Sidebar info=info collapsed=collapsed/>
        <div class="nav-scrim" on:click=move |_| nav_open.set(false)></div>
        <main id="main" class="content main-col">
            <Transition fallback=|| ()>
                {move || info.get().map(|r| match r {
                    Ok(s) => {
                        let expiry = s.password_expires_in_days.map(|days| view! {
                            <div class="alert alert-warn" role="status">
                                <span>{move || crate::i18n::password_expires(i18n.lang(), days)}</span>
                                {s.change_password_url.clone().map(|href| view! {
                                    " " <a href=href target="_blank" rel="noopener noreferrer">{move || i18n.t(K::ChangePassword)}</a>
                                })}
                            </div>
                        });
                        let fallback = s.region_fallback.map(|lost| view! {
                            <div class="alert alert-info" role="status">
                                <span>{move || i18n.t(K::RegionFallback)}" "<strong>{s.region.clone()}</strong>"."</span>
                                <code>{lost}</code>
                            </div>
                        });
                        Some(view! { {expiry} {fallback} }.into_any())
                    }
                    Err(e) => Some(view! { <ErrorBox message=e.to_string()/> }.into_any()),
                })}
            </Transition>
            <ErrorBoundary fallback=|errors| view! {
                <ErrorPage error=AppError::internal(
                    errors.get().into_iter().map(|(_, e)| e.to_string()).collect::<Vec<_>>().join("\n")
                )/>
            }>
                // A direct URL to a panel this region doesn't offer, or
                // one the user's roles don't allow.
                // Capabilities from `info`, not `dialogs.caps`: the effect above fills
                // those only in the browser, so during SSR they were the defaults, where
                // `Requires::Plugin` fails and every plugin page rendered *Service not
                // available* until hydration. `info` never refetches, so the outlet is
                // built once; the memo keeps navigation between allowed pages from
                // rebuilding it. If `info` failed (the box above says why) the page answers.
                <Transition fallback=|| ()>
                    {move || info.get().map(|r| {
                        let session = r.ok();
                        // Before the outlet renders, so pages' `caps()` and `prefs()`
                        // (columns, tabs, actions) see this session's on the server too;
                        // the effect above runs only in the browser, after hydration.
                        if let Some(s) = &session {
                            dialogs.caps.set(s.capabilities.clone());
                            dialogs.prefs.set(s.prefs.clone());
                        }
                        let caps = session.map(|s| s.capabilities);
                        let gate = Memo::new(move |_| caps.as_ref().and_then(|c| nav::unavailable(&location.pathname.get(), c)));
                        move || match gate.get() {
                            None => view! { <Outlet/> }.into_any(),
                            Some(kind @ ErrorKind::Forbidden) => view! { <ErrorPage error=AppError::new(kind, "this page needs a role you don't have")/> }.into_any(),
                            Some(kind) => view! { <ErrorPage error=AppError::new(kind, "not offered by this region")/> }.into_any(),
                        }
                    })}
                </Transition>
            </ErrorBoundary>
        </main>
        </div>
        <DialogHost/>
        <crate::components::jobs::JobsTray/>
    }
}

/// The Admin search box of the top bar (roadmap 175): always in the markup (so hydration matches
/// the server's), shown to admins on the Admin dashboard's pages, and sends
/// the text to `/admin/search?q=`.
#[component]
fn AdminSearchBox(admin: bool) -> impl IntoView {
    let i18n = use_i18n();
    let location = use_location();
    let navigate = use_navigate();
    let text = RwSignal::new(String::new());
    let on_admin = move || location.pathname.get().starts_with("/admin");
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let q = text.get_untracked();
        let q = q.trim();
        if !q.is_empty() {
            let mut query = leptos_router::params::ParamsMap::new();
            query.replace("q", q.to_string());
            navigate(&format!("/admin/search{}", query.to_query_string()), Default::default());
        }
    };
    // An expandable bubble: a magnifier in the top bar that grows into a search field on click
    // (width animation in CSS), collapses on Escape or on losing focus while empty.
    let open = RwSignal::new(false);
    let input = NodeRef::<leptos::html::Input>::new();
    let slot = NodeRef::<leptos::html::Span>::new();
    let expand = move |_| {
        // On phones the bubble spans the whole top bar: tell the CSS how far the slot is from the
        // left edge of the screen so it can grow from there.
        if let Some(el) = slot.get() {
            let x = el.get_bounding_client_rect().left();
            let _ = leptos::web_sys::HtmlElement::style(&el).set_property("--sx", &format!("{x}px"));
        }
        open.set(true);
        if let Some(el) = input.get() {
            let _ = el.focus();
        }
    };
    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Escape" {
            text.set(String::new());
            open.set(false);
        }
    };
    let on_blur = move |_| {
        if text.with_untracked(String::is_empty) {
            open.set(false);
        }
    };
    view! {
        <span class="admin-search-slot" node_ref=slot class:hidden=move || !(admin && on_admin())>
        <form class="admin-search" role="search" class:open=move || open.get() on:submit=submit>
            <button type="button" class="sf-toggle" aria-label=move || i18n.t(K::AdminSearch)
                aria-expanded=move || open.get().to_string() on:click=expand>
                <svg aria-hidden="true" viewBox="0 0 24 24" width="24" height="24" fill="currentColor">
                    <path d="M10.38 2.26A7.75 7.75 0 0 1 17.75 10l-.01.38a7.75 7.75 0 0 1-1.756 4.544l5.546 5.546a.75.75 0 1 1-1.06 1.06l-5.546-5.546A7.75 7.75 0 0 1 10 17.75a7.75 7.75 0 0 1-7.74-7.37L2.25 10A7.75 7.75 0 0 1 10 2.25zM10 3.75A6.25 6.25 0 0 0 3.75 10l.008.308A6.25 6.25 0 0 0 16.25 10l-.008-.308a6.25 6.25 0 0 0-5.934-5.934z"></path>
                </svg>
            </button>
            <input id="admin-search-input" type="search" node_ref=input prop:value=move || text.get()
                placeholder=move || i18n.t(K::AdminSearchHint) tabindex=move || if open.get() { "0" } else { "-1" }
                on:input=move |ev| text.set(event_target_value(&ev)) on:keydown=on_key on:blur=on_blur
                aria-label=move || i18n.t(K::AdminSearch) maxlength="100" autocomplete="off"/>
            <button type="button" class="sf-clear" class:hidden=move || text.with(String::is_empty)
                aria-label=move || i18n.t(K::Clear)
                on:click=move |_| { text.set(String::new()); if let Some(el) = input.get() { let _ = el.focus(); } }>
                <svg aria-hidden="true" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">
                    <path d="M6 6l12 12M18 6L6 18"></path>
                </svg>
            </button>
        </form>
        </span>
    }
}

/// The read-only / dry-run badge (nothing when writes are on). At phone width
/// only its eye shows: it is a safety signal, never hidden.
#[component]
fn WriteBadge(mode: WriteMode) -> impl IntoView {
    let i18n = use_i18n();
    match mode {
        WriteMode::Off => view! {
            <span class="badge-ro" title=move || i18n.t(K::ReadOnlyHint)>
                <EyeIcon/>
                <span class="badge-ro-text">{move || i18n.t(K::ReadOnly)}</span>
            </span>
        }
        .into_any(),
        WriteMode::DryRun => view! {
            <span class="badge-ro dry" title=move || i18n.t(K::DryRunHint)>
                <EyeIcon/>
                <span class="badge-ro-text">{move || i18n.t(K::DryRunBadge)}</span>
            </span>
        }
        .into_any(),
        WriteMode::On => ().into_any(),
    }
}

/// Name of the cookie that remembers a collapsed sidebar.
pub const SIDEBAR_COOKIE: &str = "ml_sidebar";

/// Whether the sidebar starts collapsed: the `ml_sidebar` cookie on the server (rendered as
/// `<html data-sidebar="collapsed">` by `app::shell`, so there is no flash), what the server put
/// on `<html>` in the browser.
pub fn initial_sidebar_collapsed() -> bool {
    #[cfg(feature = "ssr")]
    {
        use_context::<http::request::Parts>().is_some_and(|parts| {
            parts
                .headers
                .get_all(http::header::COOKIE)
                .iter()
                .filter_map(|v| v.to_str().ok())
                .find_map(|c| crate::i18n::cookie_value(c, SIDEBAR_COOKIE))
                .is_some_and(|v| v == "collapsed")
        })
    }
    #[cfg(all(feature = "hydrate", not(feature = "ssr")))]
    {
        document()
            .document_element()
            .and_then(|e| e.get_attribute("data-sidebar"))
            .is_some_and(|v| v == "collapsed")
    }
    #[cfg(not(any(feature = "ssr", feature = "hydrate")))]
    {
        false
    }
}

/// Whether the window is narrow enough for the sidebar to be a drawer (the stylesheet's 900px).
fn narrow() -> bool {
    #[cfg(feature = "hydrate")]
    {
        window()
            .inner_width()
            .ok()
            .and_then(|w| w.as_f64())
            .is_some_and(|w| w <= 900.0)
    }
    #[cfg(not(feature = "hydrate"))]
    false
}

/// Collapses or expands the sidebar, on `<html data-sidebar>` and in the `ml_sidebar` cookie.
fn set_collapsed(collapsed: RwSignal<bool>, c: bool) {
    collapsed.set(c);
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen::JsCast;
        let doc = document();
        if let Some(html) = doc.document_element() {
            let _ = if c {
                html.set_attribute("data-sidebar", "collapsed")
            } else {
                html.remove_attribute("data-sidebar")
            };
        }
        if let Ok(d) = doc.dyn_into::<web_sys::HtmlDocument>() {
            let v = if c { "collapsed" } else { "expanded" };
            let _ = d.set_cookie(&format!("{SIDEBAR_COOKIE}={v}; Path=/; Max-Age=31536000; SameSite=Lax"));
        }
    }
}

/// The top bar's ☰: on a wide screen it collapses the sidebar to a rail of icons and back
/// (remembered in the `ml_sidebar` cookie); on a narrow one it opens the sidebar as a drawer.
#[component]
fn NavToggle(collapsed: RwSignal<bool>, open: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let expanded = RwSignal::new(!collapsed.get_untracked());
    let toggle = move |_| {
        if narrow() {
            open.update(|o| *o = !*o);
            expanded.set(open.get_untracked());
            return;
        }
        set_collapsed(collapsed, !collapsed.get_untracked());
    };
    // A drawer closed by navigation reads as collapsed again; on a wide screen `expanded`
    // follows `collapsed`, also when the rail (`Sidebar`) expands it.
    Effect::new(move |_| {
        if !open.get() && narrow() {
            expanded.set(false);
        }
    });
    Effect::new(move |_| {
        let c = collapsed.get();
        if !narrow() {
            expanded.set(!c);
        }
    });
    view! {
        <button type="button" class="nav-toggle" aria-controls="sidebar"
            aria-expanded=move || expanded.get().to_string()
            aria-label=move || i18n.t(K::Navigation) title=move || i18n.t(K::Navigation)
            on:click=toggle>
            <svg aria-hidden="true" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor"
                stroke-width="2" stroke-linecap="round">
                <path d="M4 6h16M4 12h16M4 18h16"></path>
            </svg>
        </button>
    }
}

/// The menu of a dashboard by its name.
fn groups_of(dashboard: K) -> &'static [nav::Group] {
    match dashboard {
        K::Admin => nav::ADMIN_NAV,
        K::Identity => nav::IDENTITY_NAV,
        _ => nav::PROJECT_NAV,
    }
}

/// The left sidebar (Cloud Portal's menu): the current view's (*Project* or *Admin*) first group
/// as flat items under *General*, its other groups under *Infrastructure*, then *Management*
/// (*Identity*, *API Access*, *Quotas*, in both views), and for admins the two views as chips at
/// the bottom. Each group rolls open in place, one at a time (the active group is open from the
/// server's render, and a group's row is a link, so it works before hydration). Collapsed, each group is one
/// icon that goes to the group's page and leaves the sidebar collapsed.
/// From the session's capabilities, in a transition, so the server renders this session's menu.
#[component]
fn Sidebar(info: Resource<Result<SessionInfo, AppError>>, collapsed: RwSignal<bool>) -> impl IntoView {
    let i18n = use_i18n();
    let location = use_location();
    // *Project* or *Admin*; the *Management* pages keep the one the user came from.
    let current_view = Memo::new(move |last: Option<&K>| {
        nav::view_of(&location.pathname.get()).unwrap_or_else(|| last.copied().unwrap_or(K::Project))
    });
    let active_group = move || nav::active_group(&location.pathname.get()).map(|g| g.label);
    let active_panel_memo = Memo::new(move |_| nav::active(&location.pathname.get()).map(|(_, p)| p.href));
    let active_panel = move || active_panel_memo.get();
    // The one open group: the page's after every navigation, so the previous one folds.
    let open = RwSignal::new(nav::active_group(&location.pathname.get_untracked()).map(|g| g.label));
    Effect::new(move |_| open.set(active_group()));

    // A flat item: a panel's own row.
    let item = move |p: &'static nav::Panel| {
        let (href, label) = (p.href, p.label);
        view! {
            <A href=href exact=matches!(href, "/project" | "/admin")
                attr:class="side-item"
                attr:data-sel=move || (active_panel() == Some(href)).then_some("")
                attr:title=move || i18n.t(label)>
                <NavIcon icon=panel_icon(href)/>
                <span>{move || i18n.t(label)}</span>
            </A>
        }
    };
    // A group's row and its panels. The row goes to the group's page; clicked again there, it
    // folds or unfolds the panels (not on the collapsed sidebar, which shows none).
    let group_row = move |dash: K, g: &'static nav::Group, panels: Vec<&'static nav::Panel>| {
        let group = g.label;
        let is_active = move || active_group() == Some(group);
        let section = nav::section_path(dash, g);
        let on_section = {
            let section = section.clone();
            Memo::new(move |_| location.pathname.get() == section)
        };
        let navigate = use_navigate();
        let expanded = move || open.get() == Some(group);
        let roll = format!("side-roll-{}", nav::slug(group));
        view! {
            <div class="side-group" class:open=expanded>
                // A link, so it works before hydration.
                <a href=section.clone()
                    class=move || match (on_section.get(), is_active()) {
                        (true, _) => "side-item current here",
                        (_, true) => "side-item current",
                        _ => "side-item",
                    }
                    aria-expanded=move || expanded().to_string()
                    aria-controls=roll.clone()
                    title=move || i18n.t(group)
                    on:click=move |ev| {
                        ev.prevent_default();
                        if !on_section.get_untracked() {
                            open.set(Some(group));
                            navigate(&section, Default::default());
                        } else if !collapsed.get_untracked() || narrow() {
                            open.update(|o| *o = (*o != Some(group)).then_some(group));
                        }
                    }>
                    <NavIcon icon=group_icon(group)/>
                    <span>{move || i18n.t(group)}</span>
                    <svg class="chev" aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none"
                        stroke="currentColor" stroke-width="2"><path d="m9 6 6 6-6 6"></path></svg>
                </a>
                // The roll-out: the row's height eases open and shut (`.side-roll`).
                <div class="side-roll" id=roll.clone()>
                    <div>
                        <ul class="side-panels">
                            {panels.into_iter().map(|p| {
                                let (href, label) = (p.href, p.label);
                                view! {
                                    <li>
                                        <A href=href attr:data-sel=move || (active_panel() == Some(href)).then_some("")>
                                            {move || i18n.t(label)}
                                        </A>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    </div>
                </div>
            </div>
        }
    };
    view! {
        <aside class="sidebar" id="sidebar" aria-label=move || i18n.t(K::Navigation)>
            <Transition fallback=|| ()>
                {move || info.get().and_then(Result::ok).map(|s| {
                    let caps = StoredValue::new(s.capabilities);
                    let admin = caps.with_value(|c| needs::ADMIN.met(c));
                    view! {
                        <nav class="side-nav" aria-label="Panels">
                            {move || caps.with_value(|c| {
                                let dash = current_view.get();
                                let mut groups = groups_of(dash)
                                    .iter()
                                    .filter_map(|g| g.visible(c).map(|panels| (g, panels)));
                                let general: Vec<_> = groups
                                    .next()
                                    .map(|(_, panels)| panels.into_iter().filter(|p| !nav::managed(p.href)).collect())
                                    .unwrap_or_default();
                                let infrastructure: Vec<_> = groups.collect();
                                let identity = &nav::IDENTITY_NAV[0];
                                // *API Access*, then *Quotas*.
                                let managed: Vec<_> = ["/project/api_access", "/project/quotas"]
                                    .into_iter()
                                    .filter_map(|href| nav::active(href).map(|(_, p)| p))
                                    .filter(|p| p.requires.met(c))
                                    .collect();
                                view! {
                                    {general.into_iter().map(item).collect_view()}
                                    {(!infrastructure.is_empty()).then(|| view! { <SideTitle label=K::Infrastructure/> })}
                                    {infrastructure.into_iter().map(|(g, panels)| group_row(dash, g, panels)).collect_view()}
                                    <SideTitle label=K::Management/>
                                    {identity.visible(c).map(|panels| group_row(K::Identity, identity, panels))}
                                    {managed.into_iter().map(item).collect_view()}
                                }
                            })}
                        </nav>
                        // Mística's chips; someone without the admin role has one view only.
                        {admin.then(|| view! {
                            <nav class="side-views" aria-label=move || i18n.t(K::ViewSwitch)>
                                {[(K::Project, "/project"), (K::Admin, "/admin")].map(|(label, href)| view! {
                                    <A href=href
                                        attr:class=move || if current_view.get() == label { "chip current" } else { "chip" }
                                        attr:aria-current=move || (current_view.get() == label).then_some("true")
                                        attr:title=move || i18n.t(label)>
                                        <NavIcon icon=view_icon(label)/>
                                        <span>{move || i18n.t(label)}</span>
                                    </A>
                                }).collect_view()}
                            </nav>
                        })}
                    }
                })}
            </Transition>
        </aside>
    }
}

/// A section of the sidebar as Mística draws it: a divider and a title that folds away when the
/// sidebar collapses (the divider stays).
#[component]
fn SideTitle(label: K) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <div class="side-sep" role="separator"></div>
        <div class="side-title"><div><span>{move || i18n.t(label)}</span></div></div>
    }
}

/// A sidebar icon: a line drawing (one path, stroked) or a filled Mística icon (its paths, filled).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Icon {
    Line(&'static str),
    Fill(&'static [&'static str]),
}

/// A 20px icon of the sidebar.
#[component]
fn NavIcon(icon: Icon) -> impl IntoView {
    match icon {
        Icon::Line(d) => view! {
            <svg aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor"
                stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
                <path d=d></path>
            </svg>
        }
        .into_any(),
        Icon::Fill(paths) => view! {
            <svg aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="currentColor">
                {paths.iter().map(|d| view! { <path d=*d></path> }).collect_view()}
            </svg>
        }
        .into_any(),
    }
}

const ICON_DOT: Icon = Icon::Line("M12 14a2 2 0 1 0 0-4 2 2 0 0 0 0 4Z");
const ICON_GRID: Icon = Icon::Line("M3 3h7v9H3zM14 3h7v5h-7zM14 12h7v9h-7zM3 16h7v5H3z");
// Mística's own icons, from `mistica-icons` (Telefónica skin in `mistica-web`'s Storybook): the
// *API Access* panel and the Admin view.
/// `IconTerminalConsoleLight`.
const ICON_API: Icon = Icon::Fill(&[
    "M7.47 8.47a.75.75 0 0 1 1.06 0l3 3a.75.75 0 0 1 0 1.06l-3 3a.75.75 0 1 1-1.06-1.06L9.94 12 7.47 9.53a.75.75 0 0 1 0-1.06M16 14.25a.75.75 0 0 1 0 1.5h-3a.75.75 0 0 1 0-1.5z",
    "M19 3.25A2.75 2.75 0 0 1 21.75 6v12A2.75 2.75 0 0 1 19 20.75H5A2.75 2.75 0 0 1 2.25 18V6A2.75 2.75 0 0 1 5 3.25zM5 4.75A1.25 1.25 0 0 0 3.75 6v12A1.25 1.25 0 0 0 5 19.25h14A1.25 1.25 0 0 0 20.25 18V6A1.25 1.25 0 0 0 19 4.75z",
]);
/// `IconSettingsCloudLight`.
const ICON_ADMIN: Icon = Icon::Fill(&[
    "M19.001 14.75a.75.75 0 0 1 .75.75v.856c.434.124.835.352 1.164.672l.742-.428a.75.75 0 0 1 .75 1.3l-.744.428c.055.218.088.443.088.672 0 .228-.032.453-.087.67l.744.43a.75.75 0 0 1-.75 1.3l-.743-.43c-.33.32-.73.549-1.164.672v.858a.75.75 0 0 1-1.5 0v-.858a2.75 2.75 0 0 1-1.165-.671l-.741.428a.75.75 0 0 1-.75-1.299l.743-.43a2.7 2.7 0 0 1-.087-.67c0-.229.032-.454.087-.672l-.743-.429a.75.75 0 0 1 .75-1.299l.74.428c.33-.32.731-.548 1.166-.672V15.5a.75.75 0 0 1 .75-.75m0 3a1.25 1.25 0 1 0 0 2.5 1.25 1.25 0 0 0 0-2.5M10.113 4.544c2.107-.641 4.442-.222 6.131 1.132 1.446 1.156 2.234 2.853 2.153 4.605h.14a4.2 4.2 0 0 1 2.98 1.24.75.75 0 0 1-1.064 1.059 2.7 2.7 0 0 0-1.917-.799h-.99a.75.75 0 0 1-.732-.913c.325-1.464-.227-2.997-1.506-4.02l-.001-.001c-1.287-1.032-3.104-1.37-4.756-.868-1.65.503-2.834 1.749-3.162 3.22a.75.75 0 0 1-.732.586c-2.185 0-3.907 1.698-3.907 3.732s1.722 3.733 3.908 3.737H12a.75.75 0 0 1 0 1.5H6.656c-2.958-.005-5.406-2.32-5.406-5.238 0-2.725 2.139-4.926 4.834-5.202.605-1.788 2.113-3.186 4.03-3.77",
]);

/// The icon of a view's chip at the bottom of the sidebar.
fn view_icon(label: K) -> Icon {
    match label {
        K::Admin => ICON_ADMIN,
        _ => Icon::Line("M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"),
    }
}

/// The icon of a panel shown as a flat sidebar item (each dashboard's first group).
fn panel_icon(href: &str) -> Icon {
    match href {
        "/project" | "/admin" => ICON_GRID,
        "/project/quotas" => Icon::Line("M4 20V10M10 20V4M16 20v-7M2 20h20"),
        "/project/api_access" => ICON_API,
        _ => ICON_DOT,
    }
}

/// The icon of a panel group of the sidebar: Mística's, the same as on the group's page.
fn group_icon(label: K) -> Icon {
    Icon::Fill(crate::pages::section::group_icon(label))
}

/// The header's *Region* menu; `details` is shared through `RegionMenuRef` so an error page can
/// open it to suggest another region.
#[component]
fn RegionMenu(info: SessionInfo, details: NodeRef<Details>) -> impl IntoView {
    let i18n = use_i18n();
    let current = info.region.clone();
    view! {
        <details class="menu region-menu" node_ref=details>
            <summary>
                <span class="menu-label">{move || i18n.t(K::Region)}":"</span>
                <strong>{if current.is_empty() { "-".to_string() } else { current.clone() }}</strong>
                <Caret/>
            </summary>
            <ul class="menu-list" role="menu">
                <RegionChoices info on_pick=move || close(details)/>
            </ul>
        </details>
    }
}

/// The session's regions as radio items (`<li>`s); a pick switches region and
/// reloads. Shared by the region menu and the phone's *Account* sheet.
#[component]
fn RegionChoices(info: SessionInfo, #[prop(into)] on_pick: Callback<()>) -> impl IntoView {
    info.regions
        .into_iter()
        .map(|r| {
            let selected = r == info.region;
            let target = r.clone();
            view! {
                <li>
                    <button type="button" role="menuitemradio" aria-checked=selected.to_string()
                        class:selected=selected
                        on:click=move |_| {
                            on_pick.run(());
                            let target = target.clone();
                            spawn_local(async move {
                                match switch_region(target).await {
                                    Ok(()) => hard_reload(None),
                                    Err(e) if e.kind == ErrorKind::Unauthenticated => hard_reload(Some("/login")),
                                    Err(_) => {}
                                }
                            });
                        }>
                        {r}
                    </button>
                </li>
            }
        })
        .collect_view()
}

/// The header's project menu: the current project's name, and the projects to switch to.
#[component]
fn ProjectMenu(info: SessionInfo) -> impl IntoView {
    let i18n = use_i18n();
    let details = NodeRef::<Details>::new();
    view! {
        <details class="menu project-menu" node_ref=details>
            <summary title=move || i18n.t(K::SwitchProject)>
                <MisticaIcon paths=mistica::FOLDER/>
                <span class="sr-only">{move || i18n.t(K::SwitchProject)}</span>
                <span class="project-name">{info.project.name.clone()}</span>
                <Caret/>
            </summary>
            <div class="menu-list wide" role="menu">
                <ProjectChoices info on_pick=move || close(details)/>
            </div>
        </details>
    }
}

/// The project search and the user's projects; a pick switches project.
/// Shared by the project menu and the phone's *Account* sheet.
#[component]
fn ProjectChoices(info: SessionInfo, #[prop(into)] on_pick: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let query = RwSignal::new(String::new());
    let projects = StoredValue::new(info.projects);
    let current_id = info.project.id;
    view! {
        <input class="menu-search" type="search"
            placeholder=move || i18n.t(K::SearchProjects)
            aria-label=move || i18n.t(K::SearchProjects)
            on:input=move |ev| query.set(event_target_value(&ev))/>
        <ul>
            {move || {
                let q = query.get().to_lowercase();
                let current_id = current_id.clone();
                projects.with_value(|ps| ps.iter()
                    .filter(|p| q.is_empty() || p.name.to_lowercase().contains(&q))
                    .map(|p| {
                        let selected = p.id == current_id;
                        let id = p.id.clone();
                        view! {
                            <li>
                                <button type="button" role="menuitemradio"
                                    aria-checked=selected.to_string() class:selected=selected
                                    on:click=move |_| {
                                        on_pick.run(());
                                        set_active_project(id.clone());
                                    }>
                                    {p.name.clone()}
                                </button>
                            </li>
                        }
                    })
                    .collect_view())
            }}
        </ul>
    }
}

/// A stand-alone language menu (the login page's header); signed in, the user menu has one.
#[component]
pub fn LanguageMenu() -> impl IntoView {
    let i18n = use_i18n();
    let details = NodeRef::<Details>::new();
    view! {
        <details class="menu" node_ref=details>
            <summary>
                <svg aria-hidden="true" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2">
                    <circle cx="12" cy="12" r="9"></circle>
                    <path d="M3 12h18M12 3c2.5 2.7 3.8 5.7 3.8 9S14.5 18.3 12 21c-2.5-2.7-3.8-5.7-3.8-9S9.5 5.7 12 3Z"></path>
                </svg>
                <span class="sr-only">{move || i18n.t(K::Language)}</span>
                {move || i18n.lang().cookie_value().to_uppercase()}
                <Caret/>
            </summary>
            <ul class="menu-list" role="menu">
                <LanguageChoices on_pick=move || close(details)/>
            </ul>
        </details>
    }
}

/// The languages as radio items (`<li>`s), applied instantly; shared by the
/// login page's menu and the user menu.
#[component]
fn LanguageChoices(#[prop(into)] on_pick: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    Lang::ALL
        .into_iter()
        .map(|l| {
            view! {
                <li>
                    <button type="button" role="menuitemradio" lang=l.tag()
                        aria-checked=move || (i18n.lang() == l).to_string()
                        class:selected=move || i18n.lang() == l
                        on:click=move |_| { i18n.set(l); on_pick.run(()); }>
                        {l.native_name()}
                    </button>
                </li>
            }
        })
        .collect_view()
}

/// Auto / Light / Dark as three joined buttons (a segmented control), labelled
/// by the heading whose id is `labelledby`.
#[component]
fn ThemeSegments(labelledby: &'static str) -> impl IntoView {
    let i18n = use_i18n();
    let theme = use_theme();
    view! {
        <div class="segmented" role="radiogroup" aria-labelledby=labelledby>
            {Theme::ALL.into_iter().map(|t| view! {
                <button type="button" role="radio"
                    aria-checked=move || (theme.get() == t).to_string()
                    aria-label=move || i18n.t(t.label())
                    title=move || i18n.t(t.label())
                    class:selected=move || theme.get() == t
                    on:click=move |_| theme.set(t)>
                    <ThemeIcon theme=t/>
                </button>
            }).collect_view()}
        </div>
    }
}

/// Auto: a half-filled circle; Light: a sun; Dark: a crescent moon.
#[component]
fn ThemeIcon(theme: Theme) -> impl IntoView {
    let shape = match theme {
        Theme::System => view! {
            <circle cx="12" cy="12" r="8"></circle>
            <path d="M12 4a8 8 0 0 1 0 16Z" fill="currentColor"></path>
        }
        .into_any(),
        Theme::Light => view! {
            <circle cx="12" cy="12" r="4"></circle>
            <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"></path>
        }
        .into_any(),
        Theme::Dark => view! { <path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5Z"></path> }.into_any(),
    };
    view! {
        <svg aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor"
            stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            {shape}
        </svg>
    }
}

/// Auto / Light / Dark as radio items (`<li>`s), applied instantly.
#[component]
fn ThemeChoices(#[prop(into)] on_pick: Callback<()>) -> impl IntoView {
    let i18n = use_i18n();
    let theme = use_theme();
    Theme::ALL
        .into_iter()
        .map(|t| {
            view! {
                <li>
                    <button type="button" role="menuitemradio"
                        aria-checked=move || (theme.get() == t).to_string()
                        class:selected=move || theme.get() == t
                        on:click=move |_| { theme.set(t); on_pick.run(()); }>
                        {move || i18n.t(t.label())}
                    </button>
                </li>
            }
        })
        .collect_view()
}

/// Light / Dark / System switch, applied instantly.
#[component]
pub fn ThemeMenu() -> impl IntoView {
    let i18n = use_i18n();
    let details = NodeRef::<Details>::new();
    view! {
        <details class="menu" node_ref=details>
            <summary title=move || i18n.t(K::Theme)>
                <svg aria-hidden="true" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2">
                    <circle cx="12" cy="12" r="9"></circle>
                    <path d="M12 3a9 9 0 0 1 0 18Z" fill="currentColor"></path>
                </svg>
                <span class="sr-only">{move || i18n.t(K::Theme)}</span>
                <Caret/>
            </summary>
            <ul class="menu-list" role="menu">
                <ThemeChoices on_pick=move || close(details)/>
            </ul>
        </details>
    }
}

/// The top bar's user menu: an icon; inside, the user name, their domain, then [`UserItems`].
#[component]
fn UserMenu(info: SessionInfo) -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <details class="menu user-menu">
            <summary title=info.user.clone()>
                <MisticaIcon paths=mistica::USER_ACCOUNT_FILLED size=24/>
                <span class="sr-only">{info.user.clone()}</span>
            </summary>
            <div class="menu-list" role="menu">
                <div class="menu-meta">
                    {move || i18n.t(K::Domain)}": "{info.domain.clone()}
                </div>
                <UserItems info id="user-menu-theme"/>
            </div>
        </details>
    }
}

/// The user menu's items after the domain: *Theme*, *Language*, the links,
/// *Sign Out* and the Moonlight version. Shared by the user menu and the phone's
/// *Account* sheet; `id` names the theme heading, which must be unique in the page.
#[component]
fn UserItems(info: SessionInfo, id: &'static str) -> impl IntoView {
    let i18n = use_i18n();
    let languages = NodeRef::<Details>::new();
    let action = ServerAction::<Logout>::new();
    view! {
                // Picks keep the menu open, so both can be changed at once.
                <div class="menu-heading" id=id>{move || i18n.t(K::Theme)}</div>
                <ThemeSegments labelledby=id/>
                <details class="submenu" node_ref=languages>
                    <summary class="menu-item">
                        <span>{move || i18n.t(K::Language)}</span>
                        <span class="submenu-value">{move || i18n.lang().native_name()}</span>
                        <Caret/>
                    </summary>
                    <ul role="group" aria-label=move || i18n.t(K::Language)>
                        <LanguageChoices on_pick=move || close(languages)/>
                    </ul>
                </details>
                <div class="menu-sep" role="separator"></div>
                {info.help_url.clone().map(|href| view! {
                    <a class="menu-item" role="menuitem" href=href target="_blank" rel="noopener noreferrer">{move || i18n.t(K::Help)}</a>
                })}
                {info.change_password_url.clone().map(|href| view! {
                    <a class="menu-item" role="menuitem" href=href target="_blank" rel="noopener noreferrer">{move || i18n.t(K::ChangePassword)}</a>
                })}
                {info.prefs.bug_url.clone().map(|href| view! {
                    <a class="menu-item" role="menuitem" href=href target="_blank" rel="noopener noreferrer">{move || i18n.t(K::ReportBug)}</a>
                })}
                <ActionForm action=action>
                    <button type="submit" class="menu-item">{move || i18n.t(K::SignOut)}</button>
                </ActionForm>
                // The running build, from `Cargo.toml` (the same in the server and the WASM).
                <div class="menu-sep" role="separator"></div>
                <div class="menu-version">{concat!("Moonlight ", env!("CARGO_PKG_VERSION"))}</div>
    }
}

/// The ▾ after a menu's summary (decorative, `aria-hidden`).
#[component]
fn Caret() -> impl IntoView {
    view! {
        <svg class="caret" aria-hidden="true" viewBox="0 0 24 24" width="12" height="12" fill="none" stroke="currentColor" stroke-width="2.5">
            <path d="m6 9 6 6 6-6"></path>
        </svg>
    }
}

/// The Telefónica mark: five dots, three across and two down (from `new-branding/Template.svg`),
/// in `currentColor`.
#[component]
pub fn BrandMark() -> impl IntoView {
    view! {
        <svg class="brand-mark" aria-hidden="true" viewBox="40 40 26 25" width="24" height="24" fill="currentColor">
            <path d="M40.04 43.73a3.8 3.8 0 1 0 7.6 0a3.8 3.8 0 1 0 -7.6 0ZM49.07 43.73a3.8 3.8 0 1 0 7.6 0a3.8 3.8 0 1 0 -7.6 0ZM58.10 43.73a3.8 3.8 0 1 0 7.6 0a3.8 3.8 0 1 0 -7.6 0ZM49.07 52.5a3.8 3.8 0 1 0 7.6 0a3.8 3.8 0 1 0 -7.6 0ZM49.07 61.27a3.8 3.8 0 1 0 7.6 0a3.8 3.8 0 1 0 -7.6 0Z"></path>
        </svg>
    }
}

/// The eye of the dry-run [`WriteBadge`], the part that stays on narrow screens.
#[component]
fn EyeIcon() -> impl IntoView {
    view! {
        <svg aria-hidden="true" viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2.2">
            <path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Z"></path>
            <circle cx="12" cy="12" r="3"></circle>
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sidebar_entry_has_its_own_icon() {
        for p in nav::PROJECT_NAV[0].panels.iter().chain(nav::ADMIN_NAV[0].panels) {
            assert_ne!(panel_icon(p.href), ICON_DOT, "flat item {}", p.href);
        }
        for dash in [K::Project, K::Admin, K::Identity] {
            for g in nav::sections(dash) {
                assert_ne!(group_icon(g.label), ICON_DOT, "group {:?}", g.label);
            }
        }
    }

    #[test]
    fn each_view_has_its_own_icon() {
        assert_ne!(view_icon(K::Project), view_icon(K::Admin));
    }

    #[test]
    fn groups_of_matches_the_dashboard_of_its_paths() {
        for (path, label) in [
            ("/project/instances", K::Project),
            ("/admin/flavors", K::Admin),
            ("/identity/users", K::Identity),
        ] {
            let (dash, groups) = nav::dashboard(path);
            assert_eq!(dash, label);
            assert_eq!(groups_of(dash), groups);
        }
    }
}
