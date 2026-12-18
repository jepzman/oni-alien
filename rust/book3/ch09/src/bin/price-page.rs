//! The price page: type a VAT-inclusive price, see it split as the till would split it. Built with `trunk build`.
//! Every DOM call goes through web-sys, the generated bindings to the browser's own APIs.

// ANCHOR: page
#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::{JsCast, prelude::Closure};
    use web_sys::HtmlInputElement;

    let document = web_sys::window()
        .expect("a window")
        .document()
        .expect("a document");
    let input: HtmlInputElement = document
        .get_element_by_id("price")
        .expect("#price in index.html")
        .dyn_into() // an Element, checked to be an <input> at run time
        .expect("#price is an <input>");
    let output = document
        .get_element_by_id("breakdown")
        .expect("#breakdown in index.html");

    let field = input.clone();
    let on_input = Closure::<dyn FnMut()>::new(move || {
        let text = match book3_ch09::split(&field.value()) {
            Ok((gross, net, vat)) => format!("₱{gross} = ₱{net} + VAT ₱{vat}"),
            Err(e) => e.to_string(),
        };
        output.set_text_content(Some(&text));
    });
    input
        .add_event_listener_with_callback("input", on_input.as_ref().unchecked_ref())
        .expect("listen for input");
    on_input.forget(); // the page keeps the listener for as long as it is open
}
// ANCHOR_END: page

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("The price page runs in a browser: build it with `trunk build` in rust/book3/ch09.");
}
