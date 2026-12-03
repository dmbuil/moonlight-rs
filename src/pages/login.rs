//! The sign-in page: Keystone password form (domain, user, password) and, when `[login]`
//! offers them, the WebSSO choices. The browser never sees the token: the server
//! keeps it in the encrypted session cookie (AGENTS.md §1.5).

use leptos::prelude::*;
use leptos_meta::Title;

use crate::api::{Login, get_login_prefs};
use crate::components::layout::{BrandMark, LanguageMenu, ThemeMenu};
use crate::components::select::Combo;
use crate::i18n::Lang;
use crate::i18n::{K, use_i18n};
use crate::model::Choice;
use crate::model::ErrorKind;
use crate::prefs::{LoginPrefs, SsoChoice, WEBSSO_START};

/// The sign-in page (`/login`): theme and language menus, the brand, the error of the last
/// attempt (bad credentials, no project to scope to, `[login] max_failures` reached, or a
/// WebSSO callback's `?sso=` refusal), and the [`LoginForm`], drawn with the defaults until
/// the `[login]` settings load.
#[component]
pub fn LoginPage() -> impl IntoView {
    let i18n = use_i18n();
    let action = ServerAction::<Login>::new();
    // `[login]` settings; the defaults render while (or if) they cannot load.
    let prefs = Resource::new(|| (), |_| get_login_prefs());
    // `?sso=…`: why the WebSSO callback sent the browser back
    // (`server::websso::Refusal::code`).
    let query = leptos_router::hooks::use_query_map();
    let sso_error = move || {
        query.with(|q| match q.get("sso").as_deref() {
            Some("expired") => Some(i18n.t(K::SsoNotStarted)),
            Some("noprojects") => Some(i18n.t(K::NoProjects)),
            Some(_) => Some(i18n.t(K::LoginFailed)),
            None => None,
        })
    };
    let error = move || {
        action
            .value()
            .get()
            .and_then(Result::err)
            .map(|e| {
                match e.kind {
                    // Credentials were accepted but there is no project to scope to.
                    ErrorKind::Forbidden => i18n.t(K::NoProjects),
                    // `[login] max_failures` reached.
                    ErrorKind::TooManyAttempts => i18n.t(K::LoginThrottled),
                    _ => i18n.t(K::LoginFailed),
                }
            })
            .or_else(sso_error)
    };

    view! {
        <Title text=move || i18n.t(K::LoginTitle).to_string()/>
        <div class="login-page">
            <div class="login-top">
                <ThemeMenu/>
                <LanguageMenu/>
            </div>
            <div class="login-card">
                <div class="login-brand">
                    <BrandMark/>
                    <span class="brand-name">"Telefónica"</span>
                    <span class="brand-product">"Cloud Compute"</span>
                </div>
                <h1>{move || i18n.t(K::LoginTitle)}</h1>
                <p class="muted">{move || i18n.t(K::LoginSubtitle)}</p>
                {move || error().map(|e| view! { <div class="alert alert-error" role="alert">{e}</div> })}
                <Transition fallback=move || view! { <LoginForm action=action prefs=LoginPrefs::default()/> }>
                    {move || prefs.get().map(|p| view! { <LoginForm action=action prefs=p.unwrap_or_default()/> })}
                </Transition>
            </div>
        </div>
    }
}

/// The form, shaped by `[login]`: a domain text field, a dropdown of
/// `domain_choices`, or no domain at all; password autocomplete and reveal.
/// With `[websso]`, an *Authenticate using* select first: a federated choice
/// hides the credentials and makes the button submit a sibling plain form that
/// posts the choice to `WEBSSO_START`, which sends the browser to Keystone's
/// WebSSO, as Horizon does.
#[component]
fn LoginForm(action: ServerAction<Login>, prefs: LoginPrefs) -> impl IntoView {
    let i18n = use_i18n();
    let pending = action.pending();
    let reveal = RwSignal::new(false);
    let choice = RwSignal::new(prefs.websso_initial.clone());
    let federated = move || choice.with(|c| !c.is_empty() && c != SsoChoice::CREDENTIALS);
    // One choice needs no select (validation leaves it federated). The themed
    // `Combo` has no form value, so the password sign-in never submits it.
    let method = (prefs.websso_choices.len() > 1).then(|| {
        let choices = StoredValue::new(prefs.websso_choices.clone());
        let options = Signal::derive(move || {
            Some(choices.with_value(|cs| cs.iter().map(|c| Choice { value: c.id.clone(), label: sso_label(c, i18n.lang()), ..Default::default() }).collect()))
        });
        let name = Signal::derive(move || i18n.t(K::AuthenticateUsing).to_string());
        view! {
            <div class="login-field">
                <span>{move || i18n.t(K::AuthenticateUsing)}</span>
                <Combo id="websso-choice" options=options value=choice on_change=Callback::new(move |v| choice.set(v)) required=true aria_label=name/>
            </div>
        }
    });
    let domain = if prefs.domain_hidden {
        view! { <input name="domain" type="hidden" value=prefs.default_domain.clone()/> }.into_any()
    } else if prefs.domain_choices.is_empty() {
        view! {
            <label>
                <span>{move || i18n.t(K::Domain)}</span>
                <input name="domain" type="text" autocomplete="organization" value=prefs.default_domain.clone()/>
            </label>
        }
        .into_any()
    } else {
        // The themed `Combo`; a hidden input carries its value into the form.
        let picked = RwSignal::new(if prefs.domain_choices.contains(&prefs.default_domain) {
            prefs.default_domain.clone()
        } else {
            prefs.domain_choices[0].clone()
        });
        let options: Vec<Choice> = prefs
            .domain_choices
            .iter()
            .map(|d| Choice {
                value: d.clone(),
                label: d.clone(),
                ..Default::default()
            })
            .collect();
        let name = Signal::derive(move || i18n.t(K::Domain).to_string());
        view! {
            <div class="login-field">
                <span>{move || i18n.t(K::Domain)}</span>
                <Combo id="login-domain" options=Signal::stored(Some(options)) value=picked on_change=Callback::new(move |v| picked.set(v)) required=true aria_label=name/>
                <input name="domain" type="hidden" value=move || picked.get()/>
            </div>
        }
        .into_any()
    };
    let autocomplete = if prefs.password_autocomplete {
        "current-password"
    } else {
        "off"
    };
    view! {
        {prefs.message.clone().map(|m| view! { <div class="alert alert-info login-message" role="note">{m}</div> })}
        <ActionForm action=action attr:class="login-form">
            {method}
            // Collapsed rather than `display: none`, so the card eases to its new height;
            // `inert` keeps the folded fields out of the tab order and the accessibility tree.
            <div class="login-fields" class:collapsed=federated inert=federated>
                <div class="login-fields-inner">
                {domain}
                <label>
                    <span>{move || i18n.t(K::Username)}</span>
                    <input name="username" type="text" autocomplete="username" required autofocus/>
                </label>
                <label>
                    <span>{move || i18n.t(K::Password)}</span>
                    <span class="password-field">
                        <input name="password" type=move || if reveal.get() { "text" } else { "password" } autocomplete=autocomplete required/>
                        {prefs.password_reveal.then(|| view! {
                            <button type="button" class="btn-reveal" aria-pressed=move || reveal.get().to_string()
                                aria-label=move || i18n.t(if reveal.get() { K::HidePassword } else { K::ShowPassword })
                                title=move || i18n.t(if reveal.get() { K::HidePassword } else { K::ShowPassword })
                                on:click=move |_| reveal.update(|r| *r = !*r)>
                                <svg aria-hidden="true" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor"
                                    stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                    {move || if reveal.get() {
                                        view! {
                                            <path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24"></path>
                                            <path d="M1 1l22 22"></path>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"></path>
                                            <circle cx="12" cy="12" r="3"></circle>
                                        }.into_any()
                                    }}
                                </svg>
                            </button>
                        })}
                    </span>
                </label>
                </div>
            </div>
            {move || if federated() {
                // `form=`: submits the plain form below, not this `ActionForm`.
                // A same-origin POST, so no other site can start a sign-in (and
                // plant its nonce cookie) in this browser; the router leaves
                // plain form submissions alone.
                view! {
                    <button class="btn btn-primary" type="submit" form=WEBSSO_FORM>{move || i18n.t(K::SignIn)}</button>
                }.into_any()
            } else {
                view! {
                    <button class="btn btn-primary" type="submit" disabled=pending>
                        {move || if pending.get() { i18n.t(K::SigningIn) } else { i18n.t(K::SignIn) }}
                    </button>
                }.into_any()
            }}
        </ActionForm>
        // Forms cannot nest, so the federated sign-in has its own, outside the `ActionForm`.
        {(!prefs.websso_choices.is_empty()).then(|| view! {
            <form id=WEBSSO_FORM method="post" action=WEBSSO_START hidden>
                <input type="hidden" name="choice" value=move || choice.get()/>
            </form>
        })}
    }
}

/// The `id` of the plain form that posts a federated choice to `WEBSSO_START`.
const WEBSSO_FORM: &str = "websso-start";

/// A sign-in choice's text: its label, else *Keystone Credentials* for the
/// password form, else its ID.
fn sso_label(c: &SsoChoice, lang: Lang) -> String {
    match (c.label.is_empty(), c.id == SsoChoice::CREDENTIALS) {
        (false, _) => c.label.clone(),
        (true, true) => crate::i18n::t(lang, K::KeystoneCredentials).to_string(),
        (true, false) => c.id.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_in_choices_show_their_label_or_a_translated_default() {
        let c = |id: &str, label: &str| SsoChoice {
            id: id.into(),
            label: label.into(),
        };
        assert_eq!(sso_label(&c("oidc", "ACME SSO"), Lang::EnUs), "ACME SSO");
        assert_eq!(sso_label(&c("credentials", ""), Lang::EnUs), "Keystone Credentials");
        assert_eq!(sso_label(&c("credentials", ""), Lang::EsEs), "Credenciales de Keystone");
        assert_eq!(sso_label(&c("saml2", ""), Lang::EnUs), "saml2", "no label: the ID");
    }
}
