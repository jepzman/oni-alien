//! Who is signed in, shared by every page through Leptos's context (chapter 12).
use leptos::prelude::*;

use super::api::{self, Me};

// ANCHOR: session
/// The app's one piece of global state. It's `Copy` (signals and resources are handles), so `provide_context` at
/// the top and `expect_context` anywhere below give every page the same session.
#[derive(Clone, Copy)]
pub struct Session {
    pub sign_in: ServerAction<api::SignIn>,
    /// Who was signed in when the page was asked for: loaded while the server renders it.
    me: Resource<Result<Me, ServerFnError>>,
    /// Who has signed in since. A memo notifies only when its value changes, so a refused attempt (None again)
    /// doesn't rebuild the form and empty it (chapter 11).
    signed_in: Memo<Option<Me>>,
}

impl Session {
    pub fn new() -> Session {
        let sign_in = ServerAction::<api::SignIn>::new();
        Session {
            sign_in,
            me: Resource::new(|| (), |_| api::who_am_i()),
            signed_in: Memo::new(move |_| sign_in.value().get().and_then(Result::ok)),
        }
    }
}

/// Shows its children to signed-in staff, and the sign-in form to anyone else. The children find who is signed
/// in with `expect_context::<Me>()`.
#[component]
pub fn SignedIn(children: ChildrenFn) -> impl IntoView {
    let session = expect_context::<Session>();
    let children = StoredValue::new(children);
    view! {
        <Suspense fallback=|| view! { <p>"Loading…"</p> }>
            {move || Suspend::new(async move {
                let already = session.me.await.ok();
                move || match session.signed_in.get().or_else(|| already.clone()) {
                    Some(who) => {
                        provide_context(who.clone()); // for the children, created just below
                        view! {
                            <p class="who">"Signed in as " {who.staff} " (" {who.role} ")"</p>
                            {children.read_value()()}
                        }.into_any()
                    }
                    None => view! { <SignIn /> }.into_any(),
                }
            })}
        </Suspense>
    }
}
// ANCHOR_END: session

// ANCHOR: sign_in
/// A real form: with JavaScript, `ActionForm` sends it to the server function and shows the result in place;
/// without, the browser posts it to /api/sign-in, which sets the cookie and sends the browser back to this page.
#[component]
fn SignIn() -> impl IntoView {
    let session = expect_context::<Session>();
    let refused = move || match session.sign_in.value().get() {
        Some(Err(e)) => Some(api::reason(e)),
        _ => None,
    };
    view! {
        <ActionForm action=session.sign_in attr:class="sign-in">
            // The names are the server function's argument names.
            <label>"Username" <input name="username" autocomplete="username" required /></label>
            <label>"Password" <input name="password" type="password" autocomplete="current-password"
                required /></label>
            <button type="submit" disabled=move || session.sign_in.pending().get()>"Sign in"</button>
            <Show when=move || refused().is_some()>
                <p class="refused" role="alert">{refused}</p>
            </Show>
        </ActionForm>
    }
}
// ANCHOR_END: sign_in
