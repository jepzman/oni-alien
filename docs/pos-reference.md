# POS reference: the rules the workshop POS follows

The facts the Rust Workshop chapters and the `rust/` code rely on, with sources and how sure we are. Plan:
`docs/PLAN-rust.md` §4a. **This app is a teaching system, not BIR-accredited, and this file is not tax advice.**

Status key: **confirmed** = read in two or more independent summaries (or answered by the CPA, §4) · **to verify** = one source or from memory;
check against the BIR's own text (bir.gov.ph) before a chapter states it as fact.

## 1. The invoice (built 2026-12-15: `rust/crates/pos-core/src/invoice.rs`, `render.rs`)

| # | Field / rule | Code | Status | Source |
| --- | --- | --- | --- | --- |
| 1 | The document is titled **"Invoice"**; POS documents titled "Official Receipt" are not valid for input tax since RR 7-2024 | `render`: `INVOICE` | confirmed | RR 7-2024; Grant Thornton, Forvis Mazars, KPMG |
| 2 | Seller's registered name, and business name / trade style if any | `Seller::registered_name`, `business_name` | confirmed | RR 7-2024 §6 (secondary summaries) |
| 3 | Seller's registered address of the place of business | `Seller::address` | confirmed | same |
| 4 | "VAT REG TIN" or "NON-VAT REG TIN" with the TIN **and branch code** | `Tin`, `VatStatus` | confirmed (exact label wording: to verify) | same |
| 5 | Date of the transaction | `InvoiceDraft::at` | confirmed | same |
| 6 | Serial number, consecutive, never skipped or reused | `InvoiceSeries` | confirmed | same |
| 7 | Quantity, unit cost and description of each item | `Line` | confirmed | same |
| 8 | VAT shown separately; VATable, VAT-exempt and zero-rated sales shown separately | `Breakdown` | confirmed | same |
| 9 | Buyer's registered name, address and TIN **for sales of ₱1,000 or more to a VAT-registered / business buyer**; not needed for end consumers; space for them on every invoice | `Buyer`, `TaxRules::buyer_details_threshold` | **to verify** (one clear source; another garbled) | JustGo Creatives; IGD |
| 10 | An invoice for every sale of **₱500 or more**; smaller sales may go on one summary invoice at day end | `TaxRules::invoice_each_sale_threshold` (stored, not yet enforced: needs the till's day-end) | **to verify** | NIRC §237 as amended by EOPT (from memory) |
| 11 | POS-printed: machine identification number (MIN) and machine serial number | `PosRegistration::min`, `serial_no` | to verify (vendor guides only) | vendor guides |
| 12 | POS-printed: acknowledgement certificate (formerly PTU) number and date | `PosRegistration::certificate_*` | to verify | RMO 24-2023; vendor guides |
| 13 | POS-printed: software provider's name, address, TIN, accreditation number and date | `SoftwareProvider` | **to verify** (from memory of RR 11-2004 era practice) | — |
| 14 | Non-VAT seller: "THIS DOCUMENT IS NOT VALID FOR CLAIM OF INPUT TAX" | `render` footer | **to verify** (older rule; not confirmed under RR 7-2024) | — |
| 15 | RR 9-2025: some registered business enterprises print "VAT on Local Sales" in place of "VAT/VAT Amount" until 31 Dec 2025 | not built (expired; shows why labels are data) | confirmed | Reyes Tacandong |

## 2. Amounts

| Rule | Code | Status |
| --- | --- | --- |
| VAT 12%; shelf prices include VAT; VAT in a price = price × 12/112 | `TaxRules::vat_in` | confirmed (NIRC §106) |
| VAT worked out once on the VATable total, not per line (one rounding) | `InvoiceDraft::breakdown` | design choice; to verify against BIR practice |
| Rounding: to the centavo, halves away from zero | `Money::mul_ratio` | design choice |
| Senior citizen / PWD: the item is VAT-exempt; take the VAT out, then 20% off the price net of VAT | `breakdown` | confirmed (RA 9994, RA 10754, RR 7-2010, RR 5-2017) |
| The discount applies only to covered goods and services for the holder's own use | `Line::discountable` per product | confirmed in outline; the covered list is to verify |
| Discount holder's name, OSCA / PWD ID number, TIN (if any) and signature on the invoice | `Discount`, `render` | to verify (from memory of RR 7-2010) |
| Non-VAT seller: discount 20% of the price; no VAT shown | `breakdown` | to verify |
| Solo parent (RA 11861) and national athlete (RA 10699) discounts | not built: rates, coverage and VAT treatment to verify before adding (Book 1 ch. 23) | to verify |
| SC/PWD discount doesn't stack with other promotions; the holder gets the better of the two | not built | to verify |

## 2a. The books (built 2026-12-15: `rust/crates/pos-core/src/ledger.rs`)

| Rule | Code | Status |
| --- | --- | --- |
| Every journal entry's debits equal its credits | `JournalEntry::new` (private fields) | standard double entry |
| A sale: Dr cash or receivable (amount due) and Dr sales discounts (SC/PWD); Cr sales by VAT category (net) and Cr output VAT | `sale_entry` | account names and discount booking to verify (question 9) |
| Posted entries are never edited; corrections are reversing entries | `Ledger::reverse` | standard practice |
| The back office's chart of accounts (20 accounts, codes by kind; SC/PWD discounts and sales returns as contra income) | `back-office/migrations/0003_ledger.sql` (Book 3 ch. 14) | **to verify** (question 9) |
| Tills' sales posted with Book 1's sale entry; refunds as credit memos through Sales returns (Dr returns and output VAT, Cr discount and cash) | `back-office/src/posting.rs` (Book 3 ch. 15) | refund documents and VAT on returns **to verify** (question 12) |
| Drawer differences to Cash short and over; card payouts clear the receivable, fees to an expense | same | standard practice; VAT on acquirer fees not handled (to verify) |
| Inventory at weighted average cost (perpetual); input VAT on VATable purchases claimed separately, worked out per supplier-invoice line | `back-office/src/inventory.rs` (Book 3 ch. 16) | method is the accountant's choice (PAS 2 allows WAC and FIFO); input VAT details **to verify** |
| Quarterly VAT figures (2550Q) from the tills' documents, output VAT checked against the ledger; input VAT from purchases | `back-office/src/taxes.rs` (Book 3 ch. 18) | **to verify** (question 17) |
| Percentage tax for a non-VAT seller: 3% (1% from Jul 2020 to Jun 2023) of the quarter's sales | `taxes::percentage_tax_percent` | **to verify** (question 15) |
| Summary list of sales: one row per business buyer's TIN, one for the rest | `taxes::summary_list_of_sales` | **to verify** (question 17) |
| 2307 certificates received: recorded against the invoice, Dr creditable withholding tax, Cr cash on hand | `taxes::record_certificate`, `0007_withholding.sql` | **to verify** (question 16) |
| Books as CSV exports (general journal, general ledger, sales book); an append-only audit trail with a hash chain, written by triggers | `back-office/src/books.rs`, `audit.rs`, `0008_audit.sql` (Book 3 ch. 19) | registration and form of the books **to verify** (question 18) |
| The database refuses unbalanced entries and any change to posted ones | deferred constraint trigger and append-only triggers, same migration | design choice |

## 2b. X and Z readings (built 2026-12-15: `rust/crates/pos-till/src/readings.rs`, `store.rs`)

| Rule | Code | Status |
| --- | --- | --- |
| An X reading (any time) reports sales since the last Z reading and resets nothing | `Store::x_reading` | to verify (vendor guides; RR 11-2004 era practice) |
| A Z reading closes the period, has a reset counter that only increases, and is kept | `Store::z_reading`, `z_readings` table | to verify |
| An accumulated grand total that is never reset: old and new grand total on each Z reading | `old_grand_total`, `new_grand_total` (net sales of valid invoices) | **to verify**, including what it accumulates (question 13) |
| Readings show first and last invoice numbers, gross and net sales, discounts, the VAT breakdown, voids | `readings::render` | to verify (exact field list, question 13) |

## 2c. The electronic journal (built 2026-12-16: `rust/crates/pos-till/src/journal.rs`, `0004_journal.sql`)

| Rule | Code | Status |
| --- | --- | --- |
| A POS keeps an electronic journal: a copy of every document it issues, in order | `journal` table, written in the same transaction as each invoice, void and Z reading | to verify (long-standing requirement; exact contents per current issuances, question 14) |
| The journal can't be altered or deleted | SQLite triggers refuse UPDATE and DELETE; a SHA-256 hash chain shows any change; the Z reading prints the head hash | design choice; the BIR's technical requirement to verify |
| Kept for the retention period (commonly said to be five years) and given to the BIR on request, in a set format | not built: retention and export format | **to verify** (question 14) |

## 3. Example data (made up)

Kape't Tinapay Cafe & Pantry, operated by Bahay Kalakal Trading Corp., 12 Mabini St., Brgy. San Roque,
Marikina City; VAT-registered, TIN 123-456-789-00000; till MIN `SAMPLE000001`, serial `WS-TILL-01`. Prices: cappuccino
₱150, ube ensaymada ₱85, lakatan bananas ₱120/kg (VAT-exempt), Benguet ground coffee 250 g ₱395, Sagada beans 1 kg
₱1,150. Business buyer: Cafe Uno Inc., Makati. Every name, TIN and number is fictional.

## 4. Questions for the CPA (owner's decision: option c)

One short consult before the tax chapters are published, only on what is still marked "to verify". Ask, and record
the answer and the date here; then set the row's status to **confirmed (CPA, date)**.

1. Is ₱1,000 the threshold for the buyer's name, address and TIN, and does it apply to every business buyer or only
   VAT-registered ones? (§1, row 9)
2. Is ₱500 the per-sale invoice threshold, and how must the day-end summary invoice for smaller sales look? (§1, row 10)
3. Which POS details must be printed on each invoice today: MIN, machine serial number, acknowledgement certificate
   number and date, the software provider's name, address, TIN and accreditation number? (§1, rows 11–13)
4. Must a non-VAT seller's invoice still say "This document is not valid for claim of input tax"? (§1, row 14)
5. Is VAT worked out on the VATable total of the invoice, or per line, in practice and in the BIR's sample invoices?
   (§2)
6. What must the invoice show for a senior citizen or PWD sale (name, ID number, TIN, signature), and is VAT-exempt
   sales shown before or after the discount? (§2)
7. How should a non-VAT seller apply the senior citizen / PWD discount? (§2)
8. Is the electronic invoicing deadline for POS users 31 Dec 2026, or does it wait for separate regulations?
   (`docs/PLAN-rust.md` §4a)

9. Is the chart of accounts in `pos-core/src/ledger.rs` right for a small shop's sales: cash, card/e-wallet
   receivable, sales split VATable / VAT-exempt / zero-rated, **senior citizen and PWD discounts as a contra-income
   account** (debit), and output VAT payable? Is that how the discount should be booked so it can be claimed as a
   deduction (RR 7-2010)? (Book 1 ch. 24)
10. Rounding: is half away from zero, to the centavo, acceptable on invoices and in the books? (Book 1 ch. 21)
11. When a receipt fails to print and is printed again, must the reprint be marked as a copy or reprint, and must the
    reprint be recorded (in the e-journal or elsewhere)? (Book 2 ch. 7)
12. Voids and returns on a POS: may an issued invoice be voided on the till (and by whom, with what record), and how
    must a return or refund after the sale be documented: a credit memo or return slip referencing the original
    invoice, its own serial series, and how it appears in the Z reading? (Book 2 ch. 13)
13. X and Z readings: which fields must they show today (and under which issuance: RR 11-2004, RMO 24-2023,
    RMC 72-2025?), and what exactly does the accumulated grand total accumulate (gross or net sales; are voids,
    returns and discounts included)? (Book 2 ch. 14)
14. The electronic journal: what must it contain, how long must it be kept (five years, or the NIRC's general
    retention period), in what format must it be exported or submitted, and are there technical requirements for
    making it tamper-evident? (Book 2 ch. 15)

15. Percentage tax for non-VAT sellers: is it 3% of gross quarterly sales (it was 1% from 1 July 2020 to 30 June 2023
    under the CREATE Act), on sales before or after the senior citizen / PWD discount, filed quarterly on 2551Q?
    (Book 3 ch. 18)
16. Creditable withholding tax on the shop's sales to business buyers: the base (the amount net of VAT?), the rates
    (1% on goods and 2% on services from top withholding agents?), the ATC to expect (WC158?), and how a certificate
    received at the till should be recorded. (Book 3 ch. 18)
17. The 2550Q figures and the summary list of sales: is the quarterly VAT return the only VAT return since 2023, how
    are excess input VAT and the SC/PWD exempt sales reported, and from what threshold, in what format and for which
    buyers must the summary list of sales be submitted? (Book 3 ch. 18)

18. Books of accounts: which books must a small corporation keep (journal, ledger, sales and purchase books, cash
    receipts and disbursements), how must books kept in a computer system be registered with the BIR and printed or
    submitted, and for how long (five years after EOPT?) must they be kept? Is an audit trail with a hash chain, as
    built here, enough for the BIR's requirements on computerized books? (Book 3 ch. 19)

19. A POS whose database was restored from a backup can issue an invoice number a second time. What must the
    taxpayer do: report it to the BIR (how, how soon), cancel or reissue one of the invoices, and how are both sales
    recorded in the books and the Z readings? Does a gap in the numbers the back office received (a sale held by the
    till) need anything beyond the till's own records? (Book 4 ch. 6)

20. Electronic invoicing (RR 11-2025 as amended by RR 26-2025; Book 4 ch. 8). Secondary sources (2026-12-18) say: the
    first groups must issue e-invoices by 31 December 2026; POS users follow later, once the BIR's system can receive
    their data, under rules not yet issued; a Permit to Issue, then EIS certification within six months, and a
    Permit to Transmit before live data; JSON through the EIS API within three calendar days of the invoice; payloads
    signed as JWS (reportedly RS256), encryption unclear. Which of this applies to a small VAT-registered shop with
    POS tills, from when, and what exactly are the schema, signing keys and certificates, and the transmission limit?

## 5. Sources read (2026-12-15)

The BIR's own pages and the PwC and tax-centre summaries could not be opened from the build session (network
policy); re-check against them.
[RR 11-2025 (BIR)](https://bir-cdn.bir.gov.ph/BIR/pdf/RR%2011-2025.pdf) ·
[Grant Thornton on RR 7-2024](https://www.grantthornton.com.ph/insights/articles-and-updates1/lets-talk-tax/clarification-for-compliance-with-invoicing-requirements-bir-rr-no-7-2024/) ·
[KPMG](https://kpmg.com/ph/en/home/insights/2024/07/compliance-an-update-to-registration-procedures-and-invoicing-requirements.html) ·
[Forvis Mazars](https://www.forvismazars.com/ph/en/insights/tax-alerts/ease-of-paying-taxes-act/vat-invoicing-requirements-eopt-act) ·
[IGD & Associates](https://igd-associates.com/2024/04/30/eopt-rr-7-2024-amendments-on-registration-procedures-and-invoicing-requirements/) ·
[JustGo Creatives](https://justgocreatives.com/blog/the-invoice-is-now-your-proof-of-sale) ·
[PwC (not opened)](https://www.pwc.com/ph/en/tax/tax-publications/taxwise-or-otherwise/2024/eopt-invoicing-clarified.html) ·
[Reyes Tacandong on RR 9-2025](https://www.reyestacandong.com/bir-issuances-rr-no-9-2025/).
