//! The till's screen in Slint (Book 2, chapter 10): the markup in ui/till.slint is compiled to Rust by build.rs, and
//! this file connects it to the same pos-till-logic as the Tauri and egui tills.
use std::cell::RefCell;
use std::rc::Rc;

use pos_till_logic::clock::philippine_time;
use pos_till_logic::{BuyerInput, CartView, Till, TillError};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// TillWindow, TillData, TillActions, Product, CartLine, from ui/till.slint. Code that Slint generates has todo!()s
// for features the till doesn't use, so the workspace's todo lint is relaxed for it alone (Book 4, chapter 1).
// ANCHOR: generated
#[allow(clippy::todo)]
mod generated {
    slint::include_modules!();
}
use generated::*;
// ANCHOR_END: generated

// ANCHOR: show
/// Copies the cart into the screen's properties; Slint redraws whatever depends on them.
fn show_cart(window: &TillWindow, cart: &CartView) {
    let data = window.global::<TillData>();
    let lines: Vec<CartLine> = cart
        .lines
        .iter()
        .map(|line| CartLine {
            name: line.name.as_str().into(),
            quantity: line.quantity as i32,
            amount: line.amount.as_str().into(),
        })
        .collect();
    data.set_lines(ModelRc::new(VecModel::from(lines)));
    data.set_vatable_sales(cart.vatable_sales.as_str().into());
    data.set_vat_amount(cart.vat_amount.as_str().into());
    data.set_vat_exempt_sales(cart.vat_exempt_sales.as_str().into());
    data.set_total(cart.total.as_str().into());
}

/// The new cart, or the till's error message: chapter 4's `run`, once more.
fn show(window: &TillWindow, result: Result<CartView, TillError>) {
    match result {
        Ok(cart) => {
            show_cart(window, &cart);
            window.global::<TillData>().set_problem(SharedString::new());
        }
        Err(error) => window
            .global::<TillData>()
            .set_problem(error.to_string().into()),
    }
}
// ANCHOR_END: show

// ANCHOR: connect
/// Builds the window and connects every action to the till.
fn till_window() -> Result<TillWindow, slint::PlatformError> {
    let window = TillWindow::new()?;
    // The till is shared by the callbacks below, all on the UI thread: Rc and RefCell, not Arc and Mutex.
    let till = Rc::new(RefCell::new(Till::new()));

    let products: Vec<Product> = till
        .borrow()
        .catalogue()
        .into_iter()
        .map(|p| Product {
            id: p.id as i32,
            name: p.name.into(),
            price: p.price.into(),
            vat_marker: p.vat_marker.to_string().into(),
        })
        .collect();
    window
        .global::<TillData>()
        .set_products(ModelRc::new(VecModel::from(products)));
    show_cart(&window, &till.borrow().cart_view());

    let actions = window.global::<TillActions>();
    // Each callback holds a weak handle: the window owns its callbacks, so a strong one would be a cycle.
    let (weak, t) = (window.as_weak(), till.clone());
    actions.on_tapped(move |id| show(&weak.unwrap(), t.borrow_mut().add(id as usize)));
    let (weak, t) = (window.as_weak(), till.clone());
    actions.on_scanned(move |code| show(&weak.unwrap(), t.borrow_mut().scan(&code)));
    let (weak, t) = (window.as_weak(), till.clone());
    actions.on_quantity_changed(move |index, quantity| {
        let mut till = t.borrow_mut();
        let result = match quantity {
            0 => till.remove_line(index as usize),
            n => till.set_quantity(index as usize, n as u32),
        };
        show(&weak.unwrap(), result);
    });
    let (weak, t) = (window.as_weak(), till.clone());
    actions.on_cancel(move || show_cart(&weak.unwrap(), &t.borrow_mut().clear()));
    let (weak, t) = (window.as_weak(), till.clone());
    actions.on_pay(move || {
        let window = weak.unwrap();
        let mut till = t.borrow_mut();
        let now = philippine_time(std::time::SystemTime::now());
        match till.checkout(now, &BuyerInput::default(), 32) {
            Ok((_invoice, view)) => {
                let data = window.global::<TillData>();
                data.set_invoice(
                    format!("Invoice {} · ₱{}", view.invoice_number, view.total).into(),
                );
                data.set_receipt(view.receipt.into());
                show_cart(&window, &till.cart_view());
            }
            Err(error) => window
                .global::<TillData>()
                .set_problem(error.to_string().into()),
        }
    });
    let weak = window.as_weak();
    actions.on_next_customer(move || {
        weak.unwrap()
            .global::<TillData>()
            .set_invoice(SharedString::new())
    });
    Ok(window)
}

fn main() -> Result<(), slint::PlatformError> {
    till_window()?.run()
}
// ANCHOR_END: connect

#[cfg(test)]
mod tests {
    use super::*;
    use i_slint_backend_testing::ElementHandle;
    use slint::platform::{Key, WindowEvent};

    // ANCHOR: test
    #[test]
    fn scan_tap_and_pay_through_the_screen() {
        i_slint_backend_testing::init_no_event_loop(); // no window, no display
        let window = till_window().unwrap();
        window.show().unwrap();
        let find = |label: &str| {
            ElementHandle::find_by_accessible_label(&window, label)
                .next()
                .unwrap_or_else(|| panic!("nothing on screen is labelled {label:?}"))
        };

        // Type into the focused scan box and press Enter, as a keyboard-wedge scanner would.
        let scan_box = ElementHandle::find_by_element_id(&window, "TillWindow::scan")
            .next()
            .expect("the scan box");
        scan_box.set_accessible_value("4801000000030");
        for event in [
            WindowEvent::KeyPressed {
                text: Key::Return.into(),
            },
            WindowEvent::KeyReleased {
                text: Key::Return.into(),
            },
        ] {
            window.window().dispatch_event(event);
        }
        find("Cappuccino 12 oz").invoke_accessible_default_action(); // the tile's tap
        assert_eq!(window.global::<TillData>().get_total(), "235.00");

        find("Pay").invoke_accessible_default_action();
        let data = window.global::<TillData>();
        assert_eq!(data.get_invoice(), "Invoice 0000001024 · ₱235.00");
        assert!(data.get_receipt().contains("TOTAL"));
    }
    // ANCHOR_END: test
}
