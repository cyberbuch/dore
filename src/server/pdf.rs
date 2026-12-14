//! Server-side PDF генерация (фактура, товарителница, етикети) с genpdf + DejaVu Sans (кирилица).

use genpdf::elements::{FrameCellDecorator, PageBreak, Paragraph, TableLayout};
use genpdf::fonts::{FontData, FontFamily};
use genpdf::style::{Style, StyledString};
use genpdf::{Alignment, Document, Element, Margins, SimplePageDecorator, Size};
use std::sync::OnceLock;

use crate::models::{Invoice, Order};

fn fonts() -> &'static FontFamily<FontData> {
    static FONTS: OnceLock<FontFamily<FontData>> = OnceLock::new();
    FONTS.get_or_init(|| {
        let regular = FontData::new(include_bytes!("../../assets/fonts/DejaVuSans.ttf").to_vec(), None)
            .expect("DejaVuSans.ttf");
        let bold = FontData::new(include_bytes!("../../assets/fonts/DejaVuSans-Bold.ttf").to_vec(), None)
            .expect("DejaVuSans-Bold.ttf");
        FontFamily {
            regular: regular.clone(),
            bold,
            italic: regular.clone(),
            bold_italic: regular,
        }
    })
}

fn money(cents: i64) -> String {
    format!("{:.2} лв.", crate::models::from_cents(cents))
}

fn para(text: impl Into<String>, size: u8, bold: bool, align: Alignment) -> Paragraph {
    let mut st = Style::new().with_font_size(size);
    if bold {
        st = st.bold();
    }
    let mut p = Paragraph::new(StyledString::new(text.into(), st));
    p.set_alignment(align);
    p
}

fn cell(text: impl Into<String>, size: u8, bold: bool, align: Alignment) -> Box<dyn Element> {
    Box::new(para(text, size, bold, align))
}

fn new_doc(width_mm: f64, height_mm: f64, margin: f64) -> Document {
    let mut doc = Document::new(fonts().clone());
    doc.set_paper_size(Size::new(width_mm, height_mm));
    let mut decorator = SimplePageDecorator::new();
    decorator.set_margins(Margins::vh(margin, margin));
    doc.set_page_decorator(decorator);
    doc
}

fn render(doc: Document) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    doc.render(&mut buf).map_err(|e| format!("pdf render: {e}"))?;
    Ok(buf)
}

/// A4 фактура от издаден invoice запис.
pub fn invoice_pdf(inv: &Invoice) -> Result<Vec<u8>, String> {
    // Чужда валута: сумите се показват по продажния курс, а долу — ЕЦБ
    // курсът и еквивалентът в евро (счетоводно отчитане).
    let ccy = inv.currency_code.clone().unwrap_or_else(|| "EUR".to_string());
    let rate = inv.fx_rate.unwrap_or(1.0);
    let money_c = |cents: i64| -> String {
        if ccy == "EUR" {
            money(cents)
        } else {
            format!("{:.2} {}", crate::models::from_cents(cents) * rate, ccy)
        }
    };
    let mut doc = new_doc(210.0, 297.0, 12.0);
    doc.set_title(format!("Фактура {}", inv.number));

    doc.push(para("ФАКТУРА", 18, true, Alignment::Center));
    doc.push(para(format!("№ {} от {}", inv.number, &inv.date), 11, false, Alignment::Center));
    if !inv.vat_date.is_empty() {
        doc.push(para(format!("Дата на данъчно събитие: {}", inv.vat_date), 10, false, Alignment::Center));
    }
    doc.push(genpdf::elements::Break::new(6.0));

    let mut two = genpdf::elements::LinearLayout::vertical();
    let mut seller = genpdf::elements::LinearLayout::vertical();
    seller.push(para("ПРОДАВАЧ", 10, true, Alignment::Left));
    seller.push(para(&inv.seller_name, 10, false, Alignment::Left));
    if !inv.seller_eik.is_empty() {
        seller.push(para(format!("ЕИК: {}", inv.seller_eik), 10, false, Alignment::Left));
    }
    if !inv.seller_vat.is_empty() {
        seller.push(para(format!("ДДС №: {}", inv.seller_vat), 10, false, Alignment::Left));
    }
    seller.push(para(&inv.seller_address, 10, false, Alignment::Left));
    two.push(seller);

    let mut buyer = genpdf::elements::LinearLayout::vertical();
    buyer.push(para("КУПУВАЧ", 10, true, Alignment::Left));
    if inv.buyer_type == "legal" && !inv.buyer_company.is_empty() {
        buyer.push(para(&inv.buyer_company, 10, false, Alignment::Left));
        if !inv.buyer_eik.is_empty() {
            buyer.push(para(format!("ЕИК: {}", inv.buyer_eik), 10, false, Alignment::Left));
        }
        if !inv.buyer_vat.is_empty() {
            buyer.push(para(format!("ДДС №: {}", inv.buyer_vat), 10, false, Alignment::Left));
        }
    } else {
        buyer.push(para(&inv.buyer_name, 10, false, Alignment::Left));
    }
    buyer.push(para(&inv.buyer_address, 10, false, Alignment::Left));
    if !inv.buyer_country.is_empty() {
        buyer.push(para(format!("Държава: {}", inv.buyer_country), 10, false, Alignment::Left));
    }
    two.push(buyer);
    doc.push(two);
    doc.push(genpdf::elements::Break::new(8.0));

    let mut table = TableLayout::new(vec![6, 2, 2, 2, 2]);
    table.set_cell_decorator(FrameCellDecorator::new(true, true, false));
    table
        .push_row(vec![
            cell("Продукт", 9, true, Alignment::Left),
            cell("К-во", 9, true, Alignment::Right),
            cell("Ед. цена", 9, true, Alignment::Right),
            cell("ДДС %", 9, true, Alignment::Right),
            cell("Сума", 9, true, Alignment::Right),
        ])
        .map_err(|e| e.to_string())?;
    for l in &inv.lines {
        table
            .push_row(vec![
                cell(&l.name, 9, false, Alignment::Left),
                cell(format!("{}", l.quantity), 9, false, Alignment::Right),
                cell(money_c(l.unit_net_cents), 9, false, Alignment::Right),
                cell(format!("{:.0}", l.vat_rate), 9, false, Alignment::Right),
                cell(money_c(l.gross_cents), 9, false, Alignment::Right),
            ])
            .map_err(|e| e.to_string())?;
    }
    doc.push(table);
    doc.push(genpdf::elements::Break::new(6.0));

    let mut totals = genpdf::elements::LinearLayout::vertical();
    totals.push(para(format!("Общо (нето): {}", money_c(inv.total_net_cents)), 10, false, Alignment::Right));
    totals.push(para(format!("ДДС: {}", money_c(inv.total_vat_cents)), 10, false, Alignment::Right));
    totals.push(para(format!("ОБЩО ЗА ПЛАЩАНЕ: {}", money_c(inv.total_gross_cents)), 12, true, Alignment::Right));
    if ccy != "EUR" {
        totals.push(para(
            format!(
                "Курс (ЕЦБ, {}): 1 EUR = {:.4} {}",
                inv.fx_date.clone().unwrap_or_default(),
                inv.fx_rate_ecb.or(inv.fx_rate).unwrap_or(1.0),
                ccy
            ),
            9,
            false,
            Alignment::Right,
        ));
        totals.push(para(
            format!("Сума в евро: {}", money(inv.total_gross_cents)),
            9,
            false,
            Alignment::Right,
        ));
    }
    doc.push(totals);

    if !inv.note.is_empty() {
        doc.push(genpdf::elements::Break::new(8.0));
        doc.push(para(&inv.note, 9, false, Alignment::Left));
    }
    render(doc)
}

/// A4 товарителница за поръчка.
pub fn packing_slip_pdf(order: &Order) -> Result<Vec<u8>, String> {
    let mut doc = new_doc(210.0, 297.0, 12.0);
    doc.set_title(format!("Товарителница {}", order.code));

    doc.push(para("ТОВАРИТЕЛНИЦА", 16, true, Alignment::Center));
    doc.push(para(format!("Поръчка № {}", order.code), 11, false, Alignment::Center));
    if let Some(ts) = &order.created_at {
        doc.push(para(format!("Дата: {}", &ts[..ts.len().min(19)]), 10, false, Alignment::Center));
    }
    doc.push(genpdf::elements::Break::new(8.0));

    if let Some(a) = &order.address {
        let mut addr = genpdf::elements::LinearLayout::vertical();
        addr.push(para("ДОСТАВКА ДО:", 10, true, Alignment::Left));
        addr.push(para(&a.name, 11, false, Alignment::Left));
        addr.push(para(&a.street, 10, false, Alignment::Left));
        addr.push(para(format!("{}, {}", a.city, a.country), 10, false, Alignment::Left));
        addr.push(para(format!("Тел: {}", a.phone), 10, false, Alignment::Left));
        if let Some(e) = &a.email {
            addr.push(para(format!("Имейл: {}", e), 10, false, Alignment::Left));
        }
        doc.push(addr);
    }
    doc.push(genpdf::elements::Break::new(8.0));

    let mut table = TableLayout::new(vec![6, 2, 2, 2]);
    table.set_cell_decorator(FrameCellDecorator::new(true, true, false));
    table
        .push_row(vec![
            cell("Продукт", 9, true, Alignment::Left),
            cell("К-во", 9, true, Alignment::Right),
            cell("Ед. цена", 9, true, Alignment::Right),
            cell("Сума", 9, true, Alignment::Right),
        ])
        .map_err(|e| e.to_string())?;
    for l in &order.lines {
        let name = l.product.as_ref().map(|p| p.name.clone()).unwrap_or_else(|| l.product_id.clone());
        table
            .push_row(vec![
                cell(name, 9, false, Alignment::Left),
                cell(format!("{}", l.quantity), 9, false, Alignment::Right),
                cell(money(l.unit_price_cents), 9, false, Alignment::Right),
                cell(money(l.unit_price_cents * l.quantity), 9, false, Alignment::Right),
            ])
            .map_err(|e| e.to_string())?;
    }
    doc.push(table);
    doc.push(genpdf::elements::Break::new(6.0));
    doc.push(para(format!("Доставка: {}", money(order.shipping_cents)), 10, false, Alignment::Right));
    if order.discount_cents > 0 {
        doc.push(para(format!("Отстъпка: -{}", money(order.discount_cents)), 10, false, Alignment::Right));
    }
    doc.push(para(format!("Общо: {}", money(order.final_cents)), 12, true, Alignment::Right));
    render(doc)
}

/// Един етикет (courier label) — 100x150mm страница.
fn label_page(doc: &mut Document, order: &Order) {
    if let Some(a) = &order.address {
        doc.push(para("ДО:", 10, true, Alignment::Left));
        doc.push(para(&a.name, 16, true, Alignment::Left));
        doc.push(para(&a.street, 13, false, Alignment::Left));
        doc.push(para(format!("{} {}", a.city, a.country), 13, false, Alignment::Left));
        doc.push(para(format!("Тел: {}", a.phone), 12, false, Alignment::Left));
    }
    doc.push(genpdf::elements::Break::new(10.0));
    doc.push(para(format!("Поръчка № {}", order.code), 14, true, Alignment::Center));
    if let Some(carrier) = &order.shipping_carrier {
        doc.push(para(format!("Куриер: {}", carrier), 10, false, Alignment::Center));
    }
    let items: i64 = order.lines.iter().map(|l| l.quantity).sum();
    doc.push(para(format!("Бр. артикули: {}", items), 11, false, Alignment::Center));
    doc.push(para(format!("Сума за наложен платеж: {}", money(order.final_cents)), 12, true, Alignment::Center));
}

/// Един етикет за поръчка (100x150mm).
pub fn label_pdf(order: &Order) -> Result<Vec<u8>, String> {
    let mut doc = new_doc(100.0, 150.0, 8.0);
    doc.set_title(format!("Етикет {}", order.code));
    label_page(&mut doc, order);
    render(doc)
}

/// Batch етикети — по една страница на поръчка.
pub fn labels_pdf(orders: &[Order]) -> Result<Vec<u8>, String> {
    let mut doc = new_doc(100.0, 150.0, 8.0);
    doc.set_title("Етикети за доставка".to_string());
    for (i, o) in orders.iter().enumerate() {
        if i > 0 {
            doc.push(PageBreak::new());
        }
        label_page(&mut doc, o);
    }
    render(doc)
}
