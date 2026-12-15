//! The till's screen in egui (Book 2, chapter 9): the same pos-till-logic as the Tauri till, drawn again every frame.
//! There's no page, no IPC and no generated types: the screen calls the till directly.
use eframe::egui;
use pos_till_logic::clock::philippine_time;
use pos_till_logic::{BuyerInput, CartView, CheckoutView, ProductView, Till, TillError};

// ANCHOR: state
/// Everything the screen shows. egui keeps no widget tree: each frame is drawn from this.
struct TillApp {
    till: Till,
    products: Vec<ProductView>,
    cart: CartView,
    typed: String,
    problem: Option<String>,
    receipt: Option<CheckoutView>,
}

impl TillApp {
    fn new(cc: &eframe::CreationContext<'_>) -> TillApp {
        install_fonts(&cc.egui_ctx);
        cc.egui_ctx.set_theme(egui::Theme::Light);
        cc.egui_ctx.all_styles_mut(|style| {
            // egui's defaults suit a mouse; a till is used with fingers.
            for font in style.text_styles.values_mut() {
                font.size *= 1.25;
            }
            style.spacing.button_padding = egui::vec2(10.0, 6.0);
        });
        let mut till = Till::new();
        TillApp {
            products: till.catalogue(),
            cart: till.clear(),
            till,
            typed: String::new(),
            problem: None,
            receipt: None,
        }
    }

    /// Runs one action on the till, keeping the new cart or the error to show: chapter 4's `run`, without IPC.
    fn run(&mut self, action: impl FnOnce(&mut Till) -> Result<CartView, TillError>) {
        match action(&mut self.till) {
            Ok(cart) => {
                self.cart = cart;
                self.problem = None;
            }
            Err(error) => self.problem = Some(error.to_string()),
        }
    }
}
// ANCHOR_END: state

// ANCHOR: frame
impl eframe::App for TillApp {
    /// Called for every frame: on each input event, and whenever something asks for a repaint.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::right("sale")
            .exact_size(360.0)
            .resizable(false)
            .show(ui, |ui| self.sale(ui));
        egui::CentralPanel::default().show(ui, |ui| self.shop(ui));
    }
}
// ANCHOR_END: frame

impl TillApp {
    // ANCHOR: shop
    /// The left side: the scan box and the product grid.
    fn shop(&mut self, ui: &mut egui::Ui) {
        ui.heading("Kape't Tinapay");
        ui.horizontal(|ui| {
            let label = ui.label("Scan or type a barcode");
            let scan_box = ui
                .add(egui::TextEdit::singleline(&mut self.typed).desired_width(f32::INFINITY))
                .labelled_by(label.id); // so a screen reader (and the test) knows what the box is for
            if scan_box.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let code = std::mem::take(&mut self.typed);
                self.run(|till| till.scan(&code));
            }
            // A keyboard-wedge scanner types into whatever has focus: give it back every frame.
            if ui.memory(|m| m.focused().is_none()) {
                scan_box.request_focus();
            }
        });
        if let Some(problem) = &self.problem {
            ui.colored_label(egui::Color32::from_rgb(0x8A, 0x32, 0x08), problem);
        }
        ui.add_space(8.0);

        let mut tapped = None;
        egui::Grid::new("products")
            .spacing([10.0, 10.0])
            .show(ui, |ui| {
                for (n, product) in self.products.iter().enumerate() {
                    let text = format!(
                        "{}\n₱{} {}",
                        product.name, product.price, product.vat_marker
                    );
                    let tile = egui::Button::new(text)
                        .wrap()
                        .min_size(egui::vec2(150.0, 80.0));
                    if ui.add_sized([150.0, 80.0], tile).clicked() {
                        tapped = Some(product.id);
                    }
                    if n % 3 == 2 {
                        ui.end_row();
                    }
                }
            });
        if let Some(id) = tapped {
            self.run(|till| till.add(id)); // after the loop: the loop borrowed self.products
        }
    }
    // ANCHOR_END: shop

    // ANCHOR: sale
    /// The right side: the cart and its totals, or the receipt after a sale.
    fn sale(&mut self, ui: &mut egui::Ui) {
        if let Some(receipt) = &self.receipt {
            ui.heading(format!(
                "Invoice {} · ₱{}",
                receipt.invoice_number, receipt.total
            ));
            let next_customer = ui.button("Next customer").clicked();
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(egui::RichText::new(&receipt.receipt).monospace());
            });
            if next_customer {
                self.receipt = None; // after the last use of `receipt`, which borrows self.receipt
            }
            return;
        }
        ui.heading("Sale");
        if self.cart.lines.is_empty() {
            ui.label("Scan or tap a product to start a sale.");
            return;
        }
        let mut change = None;
        egui::Grid::new("cart")
            .num_columns(3)
            .striped(true)
            .show(ui, |ui| {
                for (index, line) in self.cart.lines.iter().enumerate() {
                    ui.label(&line.name);
                    ui.horizontal(|ui| {
                        if ui.small_button("−").clicked() {
                            change = Some((index, line.quantity - 1));
                        }
                        ui.label(line.quantity.to_string());
                        if ui.small_button("+").clicked() {
                            change = Some((index, line.quantity + 1));
                        }
                    });
                    ui.label(format!("₱{}", line.amount));
                    ui.end_row();
                }
            });
        match change {
            Some((index, 0)) => self.run(|till| till.remove_line(index)),
            Some((index, quantity)) => self.run(|till| till.set_quantity(index, quantity)),
            None => {}
        }
        ui.separator();
        let cart = &self.cart;
        egui::Grid::new("totals").num_columns(2).show(ui, |ui| {
            for (label, amount) in [
                ("VATable sales", &cart.vatable_sales),
                ("VAT (12%)", &cart.vat_amount),
                ("VAT-exempt sales", &cart.vat_exempt_sales),
            ] {
                ui.label(label);
                ui.label(format!("₱{amount}"));
                ui.end_row();
            }
            ui.strong("Total");
            ui.strong(format!("₱{}", cart.total));
            ui.end_row();
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Pay").clicked() {
                let now = philippine_time(std::time::SystemTime::now());
                match self.till.checkout(now, &BuyerInput::default(), 32) {
                    Ok((_invoice, view)) => {
                        self.receipt = Some(view);
                        self.cart = self.till.cart_view();
                    }
                    Err(error) => self.problem = Some(error.to_string()),
                }
            }
            if ui.button("Cancel").clicked() {
                self.cart = self.till.clear();
            }
        });
    }
    // ANCHOR_END: sale
}

// ANCHOR: fonts
/// egui's built-in proportional font has no peso sign (₱, U+20B1). eframe would look for one among the system's fonts,
/// but a till shouldn't depend on what's installed, so it brings its own: Inter, under the SIL Open Font License
/// (fonts/OFL.txt). It goes first in the list; the built-in fonts stay as fallbacks.
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../fonts/Inter-Regular.otf"
        ))),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".into());
    ctx.set_fonts(fonts);
}
// ANCHOR_END: fonts

// ANCHOR: main
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 600.0])
            .with_title("Kape't Tinapay Till (egui)"),
        ..Default::default()
    };
    eframe::run_native(
        "till-egui",
        options,
        Box::new(|cc| Ok(Box::new(TillApp::new(cc)))),
    )
}
// ANCHOR_END: main

#[cfg(test)]
mod tests {
    use super::*;
    use egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    // ANCHOR: test
    #[test]
    fn scan_tap_and_pay_through_the_screen() {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(900.0, 600.0))
            .build_eframe(|cc| TillApp::new(cc));

        // Found the way a screen reader finds them: by role and accessible name, not by position.
        harness
            .get_by_role_and_label(Role::TextInput, "Scan or type a barcode")
            .type_text("4801000000030");
        harness.key_press(egui::Key::Enter);
        harness.run();
        harness.get_by_label_contains("Cappuccino").click();
        harness.run();
        assert_eq!(harness.state().cart.total, "235.00");

        harness.get_by_label("Pay").click();
        harness.run();
        harness.get_by_label_contains("Invoice 0000001024"); // the receipt is on screen
        assert!(harness.state().cart.lines.is_empty());
    }
    // ANCHOR_END: test
}
