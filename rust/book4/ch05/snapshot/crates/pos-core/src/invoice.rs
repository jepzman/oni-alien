//! The invoice a Philippine POS must issue (RA 11976 EOPT Act, RR 7-2024).
//!
//! An [`InvoiceDraft`] is what the cashier has rung up. [`InvoiceDraft::issue`] checks it against the rules, takes the
//! next serial number from the machine's [`InvoiceSeries`] (only if every check passes, so numbers never skip) and
//! returns an [`Invoice`] with its VAT breakdown. An `Invoice` can't be built any other way, so every one in the
//! system has passed the checks.
//!
//! The required fields and their sources are listed in `docs/pos-reference.md`; several still need checking
//! against the BIR's own text.

use std::fmt;
use std::str::FromStr;

use crate::Money;
use crate::tax::{TaxRules, TaxTreatment, VatStatus};

// ---------------------------------------------------------------------------------------------------------------
// Identifiers and dates
// ---------------------------------------------------------------------------------------------------------------

/// A Philippine Taxpayer Identification Number: nine digits plus a branch code (`000` or `00000` for the head
/// office). Shown as `123-456-789-00000`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tin {
    digits: String,
}

impl Tin {
    /// Accepts digits with or without dashes and spaces: 9 digits, then a 3- to 5-digit branch code.
    pub fn parse(text: &str) -> Result<Tin, InvoiceError> {
        let digits: String = text.chars().filter(|c| !matches!(c, '-' | ' ')).collect();
        let ok = digits.chars().all(|c| c.is_ascii_digit()) && (12..=14).contains(&digits.len());
        if ok {
            Ok(Tin { digits })
        } else {
            Err(InvoiceError::BadTin(text.to_string()))
        }
    }
}

impl fmt::Display for Tin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let d = &self.digits;
        write!(f, "{}-{}-{}-{}", &d[0..3], &d[3..6], &d[6..9], &d[9..])
    }
}

/// A calendar date. Kept small on purpose: the core has no dependencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    pub fn new(year: u16, month: u8, day: u8) -> Result<Date, InvoiceError> {
        let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
        let days_in_month = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 0,
        };
        if day >= 1 && day <= days_in_month {
            Ok(Date { year, month, day })
        } else {
            Err(InvoiceError::BadDate(format!(
                "{year:04}-{month:02}-{day:02}"
            )))
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// A date and a time of day (Philippine time; the core does not handle time zones).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    pub date: Date,
    hour: u8,
    minute: u8,
}

impl DateTime {
    pub fn new(date: Date, hour: u8, minute: u8) -> Result<DateTime, InvoiceError> {
        if hour < 24 && minute < 60 {
            Ok(DateTime { date, hour, minute })
        } else {
            Err(InvoiceError::BadDate(format!(
                "{date} {hour:02}:{minute:02}"
            )))
        }
    }
}

impl fmt::Display for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {:02}:{:02}", self.date, self.hour, self.minute)
    }
}

// ANCHOR: from_str
/// "2026-12-31" → a `Date`, the way `Display` writes it; 31 February is refused. The till and the back office
/// each had a copy of this until Book 4, chapter 1 moved it here.
impl FromStr for Date {
    type Err = InvoiceError;

    fn from_str(text: &str) -> Result<Date, InvoiceError> {
        let bad = || InvoiceError::BadDate(text.to_string());
        let mut parts = text.trim().splitn(3, '-');
        let mut next = || parts.next().ok_or_else(bad);
        let (year, month, day) = (next()?, next()?, next()?);
        Date::new(
            year.parse().map_err(|_| bad())?,
            month.parse().map_err(|_| bad())?,
            day.parse().map_err(|_| bad())?,
        )
    }
}

/// "2026-12-15 09:42" → a `DateTime`, as invoices print it.
impl FromStr for DateTime {
    type Err = InvoiceError;

    fn from_str(text: &str) -> Result<DateTime, InvoiceError> {
        let bad = || InvoiceError::BadDate(text.to_string());
        let (date, time) = text.trim().split_once(' ').ok_or_else(bad)?;
        let (hour, minute) = time.split_once(':').ok_or_else(bad)?;
        DateTime::new(
            date.parse()?,
            hour.parse().map_err(|_| bad())?,
            minute.parse().map_err(|_| bad())?,
        )
    }
}
// ANCHOR_END: from_str

// ---------------------------------------------------------------------------------------------------------------
// Who is selling, on what machine, with which software
// ---------------------------------------------------------------------------------------------------------------

/// The seller, as registered with the BIR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seller {
    /// The registered name (the person or company that owns the business).
    pub registered_name: String,
    /// The business name or trade style, if different.
    pub business_name: Option<String>,
    /// The registered address of the place where the invoice is issued.
    pub address: String,
    /// TIN with the branch code of this place of business.
    pub tin: Tin,
    pub vat_status: VatStatus,
}

// ANCHOR: registration
/// The POS machine's registration. Printed on every invoice it issues.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosRegistration {
    /// Machine identification number assigned by the BIR.
    pub min: String,
    /// The machine's serial number.
    pub serial_no: String,
    /// Acknowledgement certificate (formerly permit to use) number and its date.
    pub certificate_no: String,
    pub certificate_date: Date,
}

/// The software provider's details and accreditation, printed at the foot of the invoice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoftwareProvider {
    pub name: String,
    pub address: String,
    pub tin: Tin,
    pub accreditation_no: String,
    pub accreditation_date: Date,
}
// ANCHOR_END: registration

// ---------------------------------------------------------------------------------------------------------------
// What was sold, to whom
// ---------------------------------------------------------------------------------------------------------------

/// One line of the sale. `unit_price` is the shelf price, VAT included for a VAT-registered seller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub description: String,
    pub quantity: u32,
    pub unit_price: Money,
    pub treatment: TaxTreatment,
    /// Whether a senior citizen or PWD discount may apply to this item (food, medicine and the other goods and
    /// services the laws list; set per product in the catalogue).
    pub discountable: bool,
}

impl Line {
    pub fn amount(&self) -> Money {
        self.unit_price.times(self.quantity)
    }
}

/// The buyer's details, printed in the "sold to" block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuyerDetails {
    pub name: String,
    pub address: String,
    pub tin: Tin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Buyer {
    /// A consumer buying for their own use: the "sold to" block is printed blank.
    Consumer,
    /// A business buyer. Its details are required from the buyer-details threshold upwards.
    Business(Option<BuyerDetails>),
}

// ANCHOR: discount
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiscountKind {
    SeniorCitizen,
    Pwd,
}

/// A senior citizen or PWD discount, with the identification the invoice must carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discount {
    pub kind: DiscountKind,
    pub holder_name: String,
    /// OSCA ID number for a senior citizen, PWD ID number for a person with disability.
    pub id_no: String,
    pub holder_tin: Option<Tin>,
}
// ANCHOR_END: discount

/// A sale as rung up, before it is checked and numbered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceDraft {
    pub at: DateTime,
    pub lines: Vec<Line>,
    pub buyer: Buyer,
    pub discount: Option<Discount>,
}

// ---------------------------------------------------------------------------------------------------------------
// Serial numbers
// ---------------------------------------------------------------------------------------------------------------

/// The invoice numbers of one machine: consecutive, never skipped, never reused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceSeries {
    next: u64,
}

impl InvoiceSeries {
    /// Starts a series at `first` (usually 1; a restored machine continues where its journal ends).
    pub fn starting_at(first: u64) -> InvoiceSeries {
        assert!(first >= 1, "invoice numbers start at 1");
        InvoiceSeries { next: first }
    }

    /// The number the next invoice will get.
    pub fn peek(&self) -> u64 {
        self.next
    }

    fn take(&mut self) -> u64 {
        let n = self.next;
        self.next += 1;
        n
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The issued invoice
// ---------------------------------------------------------------------------------------------------------------

// ANCHOR: amounts
/// The amounts printed on the invoice. All derived from the lines in one place, so the invoice, the Z reading and
/// the ledger can never disagree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Breakdown {
    /// Sum of all line amounts as rung up (VAT included where it applies).
    pub gross: Money,
    /// VATable sales, net of VAT.
    pub vatable_sales: Money,
    /// The VAT on the VATable sales.
    pub vat_amount: Money,
    /// VAT-exempt sales, including discounted senior citizen / PWD items at their price net of VAT.
    pub vat_exempt_sales: Money,
    pub zero_rated_sales: Money,
    /// The VAT taken off discounted senior citizen / PWD items (they are VAT-exempt).
    pub less_vat: Money,
    /// The senior citizen / PWD discount.
    pub less_discount: Money,
    /// What the customer pays.
    pub amount_due: Money,
}
// ANCHOR_END: amounts

/// An issued invoice. Only [`InvoiceDraft::issue`] makes one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invoice {
    pub number: u64,
    pub draft: InvoiceDraft,
    pub seller: Seller,
    pub pos: PosRegistration,
    pub provider: SoftwareProvider,
    pub vat_percent: i64,
    pub discount_percent: i64,
    pub amounts: Breakdown,
}

impl Invoice {
    /// The number as printed: ten digits, zero-padded.
    pub fn number_text(&self) -> String {
        format!("{:010}", self.number)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvoiceError {
    BadTin(String),
    BadDate(String),
    NoLines,
    ZeroQuantity {
        line: usize,
    },
    NegativePrice {
        line: usize,
    },
    /// A business buyer's name, address and TIN are required at or above this amount due.
    BuyerDetailsRequired {
        amount_due: Money,
        threshold: Money,
    },
    /// The discount holder's name and ID number must be recorded.
    DiscountHolderMissing,
    /// A discount was given but no line on the sale may carry it.
    NothingDiscountable,
}

impl fmt::Display for InvoiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvoiceError::BadTin(t) => write!(
                f,
                "not a valid TIN: {t:?} (9 digits and a 3- to 5-digit branch code)"
            ),
            InvoiceError::BadDate(d) => write!(f, "not a valid date or time: {d}"),
            InvoiceError::NoLines => write!(f, "the sale has no lines"),
            InvoiceError::ZeroQuantity { line } => {
                write!(f, "line {} has a quantity of zero", line + 1)
            }
            InvoiceError::NegativePrice { line } => {
                write!(f, "line {} has a negative price", line + 1)
            }
            InvoiceError::BuyerDetailsRequired {
                amount_due,
                threshold,
            } => write!(
                f,
                "a sale of ₱{amount_due} to a business needs the buyer's name, address and TIN (from ₱{threshold})"
            ),
            InvoiceError::DiscountHolderMissing => {
                write!(f, "the discount needs the holder's name and ID number")
            }
            InvoiceError::NothingDiscountable => {
                write!(f, "no item on this sale may carry the discount")
            }
        }
    }
}

impl std::error::Error for InvoiceError {}

impl InvoiceDraft {
    // ANCHOR: breakdown
    /// Works out the amounts for this sale under `rules`, for a seller with `vat_status`.
    pub fn breakdown(&self, rules: &TaxRules, vat_status: VatStatus) -> Breakdown {
        let mut b = Breakdown::default();
        let mut vatable_gross = Money::ZERO;
        let mut discount_base = Money::ZERO;
        let discounted = self.discount.is_some();

        for line in &self.lines {
            let amount = line.amount();
            b.gross += amount;
            let takes_discount = discounted && line.discountable;
            match (vat_status, line.treatment, takes_discount) {
                // A non-VAT seller shows no VAT; the discount is on the price as charged.
                (VatStatus::NonVat, _, d) => {
                    if d {
                        discount_base += amount;
                    }
                }
                // Senior citizen / PWD items are VAT-exempt: take the VAT out, then the discount off what is left.
                (VatStatus::VatRegistered, TaxTreatment::Vatable, true) => {
                    let net = rules.net_of_vat(amount);
                    b.less_vat += amount - net;
                    b.vat_exempt_sales += net;
                    discount_base += net;
                }
                (VatStatus::VatRegistered, TaxTreatment::Vatable, false) => vatable_gross += amount,
                (VatStatus::VatRegistered, TaxTreatment::Exempt, d) => {
                    b.vat_exempt_sales += amount;
                    if d {
                        discount_base += amount;
                    }
                }
                (VatStatus::VatRegistered, TaxTreatment::ZeroRated, d) => {
                    b.zero_rated_sales += amount;
                    if d {
                        discount_base += amount;
                    }
                }
            }
        }

        // VAT is worked out once on the VATable total, not per line, so the rounding happens once.
        b.vat_amount = rules.vat_in(vatable_gross);
        b.vatable_sales = vatable_gross - b.vat_amount;
        let percent = self
            .discount
            .as_ref()
            .map_or(0, |d| rules.discount_percent(d.kind));
        b.less_discount = discount_base.mul_ratio(percent, 100);
        b.amount_due = b.gross - b.less_vat - b.less_discount;
        b
    }
    // ANCHOR_END: breakdown

    /// Checks the draft, numbers it and returns the invoice. On any error no number is used.
    pub fn issue(
        self,
        series: &mut InvoiceSeries,
        rules: &TaxRules,
        seller: &Seller,
        pos: &PosRegistration,
        provider: &SoftwareProvider,
    ) -> Result<Invoice, InvoiceError> {
        if self.lines.is_empty() {
            return Err(InvoiceError::NoLines);
        }
        for (i, line) in self.lines.iter().enumerate() {
            if line.quantity == 0 {
                return Err(InvoiceError::ZeroQuantity { line: i });
            }
            if line.unit_price < Money::ZERO {
                return Err(InvoiceError::NegativePrice { line: i });
            }
        }
        if let Some(d) = &self.discount {
            if d.holder_name.trim().is_empty() || d.id_no.trim().is_empty() {
                return Err(InvoiceError::DiscountHolderMissing);
            }
            if !self.lines.iter().any(|l| l.discountable) {
                return Err(InvoiceError::NothingDiscountable);
            }
        }

        let amounts = self.breakdown(rules, seller.vat_status);
        if self.buyer == Buyer::Business(None)
            && amounts.amount_due >= rules.buyer_details_threshold
        {
            return Err(InvoiceError::BuyerDetailsRequired {
                amount_due: amounts.amount_due,
                threshold: rules.buyer_details_threshold,
            });
        }

        let discount_percent = self
            .discount
            .as_ref()
            .map_or(0, |d| rules.discount_percent(d.kind));
        Ok(Invoice {
            number: series.take(),
            draft: self,
            seller: seller.clone(),
            pos: pos.clone(),
            provider: provider.clone(),
            vat_percent: rules.vat_percent,
            discount_percent,
            amounts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tax::TaxTreatment::*;

    #[test]
    fn dates_read_back_what_they_write() {
        let at = DateTime::new(Date::new(2028, 2, 29).unwrap(), 9, 5).unwrap();
        assert_eq!(at.to_string().parse::<DateTime>().unwrap(), at);
        assert_eq!(
            " 2026-12-31 ".parse::<Date>().unwrap(),
            Date::new(2026, 12, 31).unwrap()
        );
        for bad in [
            "2026-02-29",
            "2026-13-01",
            "2026-12",
            "31/12/2026",
            "2026-12-31-1",
            "-1-12-31",
            "",
        ] {
            assert!(bad.parse::<Date>().is_err(), "{bad:?} was accepted");
        }
        for bad in [
            "2026-12-15",
            "2026-12-15 24:00",
            "2026-12-15 9h42",
            "2026-12-15 09:42:10",
        ] {
            assert!(bad.parse::<DateTime>().is_err(), "{bad:?} was accepted");
        }
    }

    fn line(
        description: &str,
        quantity: u32,
        pesos: i64,
        treatment: TaxTreatment,
        discountable: bool,
    ) -> Line {
        Line {
            description: description.into(),
            quantity,
            unit_price: Money::pesos(pesos),
            treatment,
            discountable,
        }
    }

    fn draft(lines: Vec<Line>) -> InvoiceDraft {
        let at = DateTime::new(Date::new(2026, 12, 15).unwrap(), 9, 30).unwrap();
        InvoiceDraft {
            at,
            lines,
            buyer: Buyer::Consumer,
            discount: None,
        }
    }

    fn senior() -> Discount {
        Discount {
            kind: DiscountKind::SeniorCitizen,
            holder_name: "Lourdes Reyes".into(),
            id_no: "QC-0123456".into(),
            holder_tin: None,
        }
    }

    fn setup() -> (TaxRules, Seller, PosRegistration, SoftwareProvider) {
        let seller = Seller {
            registered_name: "Test Trading Corp.".into(),
            business_name: None,
            address: "Quezon City".into(),
            tin: Tin::parse("123-456-789-00000").unwrap(),
            vat_status: VatStatus::VatRegistered,
        };
        let pos = PosRegistration {
            min: "000000000001".into(),
            serial_no: "SN1".into(),
            certificate_no: "AC-1".into(),
            certificate_date: Date::new(2026, 1, 5).unwrap(),
        };
        let provider = SoftwareProvider {
            name: "Workshop".into(),
            address: "Manila".into(),
            tin: Tin::parse("987654321000").unwrap(),
            accreditation_no: "ACC-1".into(),
            accreditation_date: Date::new(2025, 6, 1).unwrap(),
        };
        (TaxRules::philippines_2026(), seller, pos, provider)
    }

    #[test]
    fn tin_formats_and_rejects() {
        assert_eq!(
            Tin::parse("123456789000").unwrap().to_string(),
            "123-456-789-000"
        );
        assert_eq!(
            Tin::parse("123 456 789 00000").unwrap().to_string(),
            "123-456-789-00000"
        );
        assert!(Tin::parse("12345678").is_err());
        assert!(Tin::parse("12345678900A").is_err());
    }

    #[test]
    fn dates_are_checked() {
        assert!(Date::new(2028, 2, 29).is_ok());
        assert!(Date::new(2026, 2, 29).is_err());
        assert!(Date::new(2026, 13, 1).is_err());
    }

    #[test]
    fn vat_breakdown_adds_up() {
        let (rules, seller, ..) = setup();
        let d = draft(vec![
            line("Cappuccino", 2, 150, Vatable, true),
            line("Bananas", 1, 60, Exempt, true),
        ]);
        let b = d.breakdown(&rules, seller.vat_status);
        assert_eq!(b.gross, Money::pesos(360));
        assert_eq!(b.vat_amount, Money::centavos(3_214)); // 300 × 12/112 = 32.142…
        assert_eq!(b.vatable_sales, Money::centavos(26_786));
        assert_eq!(b.vat_exempt_sales, Money::pesos(60));
        assert_eq!(
            b.vatable_sales + b.vat_amount + b.vat_exempt_sales + b.zero_rated_sales,
            b.amount_due
        );
        assert_eq!(b.amount_due, b.gross);
    }

    #[test]
    fn senior_citizen_discount_removes_vat_then_takes_twenty_percent() {
        let (rules, seller, ..) = setup();
        let mut d = draft(vec![
            line("Ensaymada", 1, 112, Vatable, true),
            line("Gift card", 1, 500, Vatable, false),
        ]);
        d.discount = Some(senior());
        let b = d.breakdown(&rules, seller.vat_status);
        assert_eq!(b.less_vat, Money::pesos(12)); // 112 → 100 net of VAT
        assert_eq!(b.less_discount, Money::pesos(20)); // 20% of 100
        assert_eq!(b.vat_exempt_sales, Money::pesos(100));
        assert_eq!(b.vatable_sales + b.vat_amount, Money::pesos(500)); // the gift card keeps its VAT
        assert_eq!(b.amount_due, Money::pesos(580)); // 80 + 500
        assert_eq!(
            b.vatable_sales + b.vat_amount + b.vat_exempt_sales + b.zero_rated_sales
                - b.less_discount,
            b.amount_due
        );
    }

    #[test]
    fn non_vat_seller_shows_no_vat() {
        let (rules, ..) = setup();
        let mut d = draft(vec![line("Pandesal", 10, 5, Vatable, true)]);
        d.discount = Some(senior());
        let b = d.breakdown(&rules, VatStatus::NonVat);
        assert_eq!(b.vat_amount, Money::ZERO);
        assert_eq!(b.vatable_sales, Money::ZERO);
        assert_eq!(b.less_vat, Money::ZERO);
        assert_eq!(b.less_discount, Money::pesos(10));
        assert_eq!(b.amount_due, Money::pesos(40));
    }

    #[test]
    fn business_buyer_over_threshold_needs_details_and_no_number_is_used() {
        let (rules, seller, pos, provider) = setup();
        let mut series = InvoiceSeries::starting_at(41);
        let mut d = draft(vec![line("Coffee beans 1 kg", 2, 600, Vatable, false)]);
        d.buyer = Buyer::Business(None);
        let err = d
            .clone()
            .issue(&mut series, &rules, &seller, &pos, &provider)
            .unwrap_err();
        assert_eq!(
            err,
            InvoiceError::BuyerDetailsRequired {
                amount_due: Money::pesos(1_200),
                threshold: Money::pesos(1_000)
            }
        );
        assert_eq!(
            series.peek(),
            41,
            "a rejected sale must not use up a number"
        );

        d.buyer = Buyer::Business(Some(BuyerDetails {
            name: "Cafe Uno Inc.".into(),
            address: "Makati City".into(),
            tin: Tin::parse("111-222-333-000").unwrap(),
        }));
        let inv = d
            .issue(&mut series, &rules, &seller, &pos, &provider)
            .unwrap();
        assert_eq!(inv.number_text(), "0000000041");
        assert_eq!(series.peek(), 42);
    }

    #[test]
    fn business_buyer_under_threshold_may_stay_anonymous() {
        let (rules, seller, pos, provider) = setup();
        let mut d = draft(vec![line("Coffee beans 250 g", 1, 180, Vatable, false)]);
        d.buyer = Buyer::Business(None);
        assert!(
            d.issue(
                &mut InvoiceSeries::starting_at(1),
                &rules,
                &seller,
                &pos,
                &provider
            )
            .is_ok()
        );
    }

    #[test]
    fn discount_needs_holder_and_a_discountable_item() {
        let (rules, seller, pos, provider) = setup();
        let mut series = InvoiceSeries::starting_at(1);
        let mut d = draft(vec![line("Gift card", 1, 500, Vatable, false)]);
        d.discount = Some(senior());
        assert_eq!(
            d.clone()
                .issue(&mut series, &rules, &seller, &pos, &provider)
                .unwrap_err(),
            InvoiceError::NothingDiscountable
        );
        d.lines.push(line("Tea", 1, 90, Vatable, true));
        d.discount.as_mut().unwrap().id_no = " ".into();
        assert_eq!(
            d.issue(&mut series, &rules, &seller, &pos, &provider)
                .unwrap_err(),
            InvoiceError::DiscountHolderMissing
        );
        assert_eq!(series.peek(), 1);
    }

    #[test]
    fn empty_and_bad_lines_are_refused() {
        let (rules, seller, pos, provider) = setup();
        let mut series = InvoiceSeries::starting_at(1);
        assert_eq!(
            draft(vec![])
                .issue(&mut series, &rules, &seller, &pos, &provider)
                .unwrap_err(),
            InvoiceError::NoLines
        );
        let d = draft(vec![line("Tea", 0, 90, Vatable, false)]);
        assert_eq!(
            d.issue(&mut series, &rules, &seller, &pos, &provider)
                .unwrap_err(),
            InvoiceError::ZeroQuantity { line: 0 }
        );
    }
}
