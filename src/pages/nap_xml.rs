//! Строене на стандартизирания одиторски XML файл по приложение №38 от
//! Наредба №Н-18/2006 (алтернативен режим за електронни магазини).
//! Чисти функции без достъп до базата — тестваеми.

/// Заглавна част на файла (от настройките на магазина).
pub struct NapHeader {
    pub eik: String,
    pub e_shop_n: String,
    pub domain_name: String,
    /// 1 = собствен домейн, 2 = онлайн платформа.
    pub e_shop_type: String,
    pub creation_date: String,
    /// Календарен месец (MM), за който се подава информацията.
    pub mon: String,
    pub god: String,
}

/// Ред (артикул) в поръчка.
pub struct NapArt {
    pub name: String,
    pub quantity: f64,
    /// Единична цена без ДДС, в стотинки.
    pub unit_net_cents: i64,
    pub vat_rate: f64,
    pub vat_cents: i64,
    /// Обща сума с ДДС, в стотинки.
    pub sum_cents: i64,
}

/// Поръчка, по която е извършена доставка през периода.
pub struct NapOrder {
    /// Уникален номер на поръчката в софтуера (ord_n).
    pub order_no: String,
    pub order_date: String,
    /// Номер на документа по чл. 52о (doc_n) — фактурата, ако има.
    pub doc_no: String,
    pub doc_date: String,
    pub arts: Vec<NapArt>,
    pub total_net_cents: i64,
    pub discount_cents: i64,
    pub total_vat_cents: i64,
    pub total_gross_cents: i64,
    /// Код на начина на плащане (1..6).
    pub paym: String,
    pub pos_n: String,
    pub trans_n: String,
    pub proc_id: String,
}

/// Върната поръчка (секция rorder).
pub struct NapReturn {
    pub order_no: String,
    pub amount_cents: i64,
    pub date: String,
    /// Код на начина на връщане (1..4).
    pub paym: String,
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Сума в стотинки → "24.96" (2 знака след десетичната точка);
/// нулата е "0" — както в официалния пример.
fn cents_str(cents: i64) -> String {
    if cents == 0 {
        return "0".to_string();
    }
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.unsigned_abs();
    format!("{}{}.{:02}", sign, abs / 100, abs % 100)
}

/// Число без излишни нули: 1 → "1", 2.5 → "2.50".
fn num_str(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        format!("{:.2}", v)
    }
}

fn tag(name: &str, value: &str) -> String {
    if value.is_empty() {
        format!("<{name}/>")
    } else {
        format!("<{name}>{}</{name}>", xml_escape(value))
    }
}

/// Изгражда целия XML документ (windows независим текст; кодирането на
/// файла е UTF-8 със съответната декларация).
pub fn build_nap_xml(
    header: &NapHeader,
    orders: &[NapOrder],
    returns: &[NapReturn],
    r_total_cents: i64,
) -> String {
    let mut s = String::new();
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    s.push_str("<audit>\n");
    s.push_str(&format!("  {}\n", tag("eik", &header.eik)));
    s.push_str(&format!("  {}\n", tag("e_shop_n", &header.e_shop_n)));
    s.push_str(&format!("  {}\n", tag("domain_name", &header.domain_name)));
    s.push_str(&format!("  {}\n", tag("e_shop_type", &header.e_shop_type)));
    s.push_str(&format!("  {}\n", tag("creation_date", &header.creation_date)));
    s.push_str(&format!("  {}\n", tag("mon", &header.mon)));
    s.push_str(&format!("  {}\n", tag("god", &header.god)));

    s.push_str("  <order>\n");
    for o in orders {
        s.push_str("    <orderenum>\n");
        s.push_str(&format!("      {}\n", tag("ord_n", &o.order_no)));
        s.push_str(&format!("      {}\n", tag("ord_d", &o.order_date)));
        s.push_str(&format!("      {}\n", tag("doc_n", &o.doc_no)));
        s.push_str(&format!("      {}\n", tag("doc_date", &o.doc_date)));
        s.push_str("      <art>\n");
        for a in &o.arts {
            s.push_str("        <artenum>\n");
            s.push_str(&format!("          {}\n", tag("art_name", &a.name)));
            s.push_str(&format!(
                "          {}\n",
                tag("art_quant", &num_str(a.quantity))
            ));
            s.push_str(&format!(
                "          {}\n",
                tag("art_price", &cents_str(a.unit_net_cents))
            ));
            s.push_str(&format!(
                "          {}\n",
                tag("art_vat_rate", &num_str(a.vat_rate))
            ));
            s.push_str(&format!("          {}\n", tag("art_vat", &cents_str(a.vat_cents))));
            s.push_str(&format!("          {}\n", tag("art_sum", &cents_str(a.sum_cents))));
            s.push_str("        </artenum>\n");
        }
        s.push_str("      </art>\n");
        s.push_str(&format!(
            "      {}\n",
            tag("ord_total1", &cents_str(o.total_net_cents))
        ));
        s.push_str(&format!(
            "      {}\n",
            tag("ord_disc", &cents_str(o.discount_cents))
        ));
        s.push_str(&format!("      {}\n", tag("ord_vat", &cents_str(o.total_vat_cents))));
        s.push_str(&format!(
            "      {}\n",
            tag("ord_total2", &cents_str(o.total_gross_cents))
        ));
        s.push_str(&format!("      {}\n", tag("paym", &o.paym)));
        s.push_str(&format!("      {}\n", tag("pos_n", &o.pos_n)));
        s.push_str(&format!("      {}\n", tag("trans_n", &o.trans_n)));
        s.push_str(&format!("      {}\n", tag("proc_id", &o.proc_id)));
        s.push_str("    </orderenum>\n");
    }
    s.push_str("  </order>\n");

    s.push_str(&format!("  {}\n", tag("r_ord", &returns.len().to_string())));
    s.push_str("  <rorder>\n");
    for r in returns {
        s.push_str("    <rorderenum>\n");
        s.push_str(&format!("      {}\n", tag("r_ord_n", &r.order_no)));
        s.push_str(&format!("      {}\n", tag("r_amount", &cents_str(r.amount_cents))));
        s.push_str(&format!("      {}\n", tag("r_date", &r.date)));
        s.push_str(&format!("      {}\n", tag("r_paym", &r.paym)));
        s.push_str("    </rorderenum>\n");
    }
    s.push_str("  </rorder>\n");
    s.push_str(&format!("  {}\n", tag("r_total", &cents_str(r_total_cents))));
    s.push_str("</audit>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header() -> NapHeader {
        NapHeader {
            eik: "123456786".into(),
            e_shop_n: "RF0000001".into(),
            domain_name: "doshop.example.com".into(),
            e_shop_type: "1".into(),
            creation_date: "2026-12-13".into(),
            mon: "11".into(),
            god: "2026".into(),
        }
    }

    fn order() -> NapOrder {
        NapOrder {
            order_no: "SO261105AB1CD".into(),
            order_date: "2026-11-05".into(),
            doc_no: "2026000001".into(),
            doc_date: "2026-11-05".into(),
            arts: vec![
                NapArt {
                    name: "Мишка & клавиатура <x>".into(),
                    quantity: 1.0,
                    unit_net_cents: 2496,
                    vat_rate: 20.0,
                    vat_cents: 499,
                    sum_cents: 2995,
                },
                NapArt {
                    name: "Доставка".into(),
                    quantity: 1.0,
                    unit_net_cents: 0,
                    vat_rate: 20.0,
                    vat_cents: 0,
                    sum_cents: 0,
                },
            ],
            total_net_cents: 2496,
            discount_cents: 0,
            total_vat_cents: 499,
            total_gross_cents: 2995,
            paym: "2".into(),
            pos_n: String::new(),
            trans_n: "pi_123".into(),
            proc_id: "stripe".into(),
        }
    }

    #[test]
    fn xml_contains_all_required_elements() {
        let xml = build_nap_xml(&header(), &[order()], &[], 0);
        for tag in [
            "<audit>", "<eik>123456786</eik>", "<e_shop_n>", "<domain_name>",
            "<e_shop_type>1</e_shop_type>", "<creation_date>", "<mon>11</mon>",
            "<god>2026</god>", "<orderenum>", "<ord_n>", "<ord_d>", "<doc_n>",
            "<doc_date>", "<artenum>", "<art_name>", "<art_quant>", "<art_price>",
            "<art_vat_rate>20</art_vat_rate>", "<art_vat>", "<art_sum>",
            "<ord_total1>24.96</ord_total1>", "<ord_disc>0</ord_disc>",
            "<ord_vat>4.99</ord_vat>", "<ord_total2>29.95</ord_total2>",
            "<paym>2</paym>", "<pos_n/>", "<trans_n>pi_123</trans_n>",
            "<proc_id>stripe</proc_id>", "<r_ord>0</r_ord>", "<r_total>0</r_total>",
        ] {
            assert!(xml.contains(tag), "липсва {tag}");
        }
    }

    #[test]
    fn xml_escapes_special_characters() {
        let xml = build_nap_xml(&header(), &[order()], &[], 0);
        assert!(xml.contains("Мишка &amp; клавиатура &lt;x&gt;"));
    }

    #[test]
    fn empty_orders_still_valid_structure() {
        let xml = build_nap_xml(&header(), &[], &[], 0);
        assert!(xml.contains("<order>\n  </order>"));
        assert!(xml.contains("<r_ord>0</r_ord>"));
        assert!(!xml.contains("orderenum"));
    }

    #[test]
    fn returns_section_lists_entries() {
        let r = NapReturn {
            order_no: "SO261105AB1CD".into(),
            amount_cents: 2995,
            date: "2026-11-20".into(),
            paym: "2".into(),
        };
        let xml = build_nap_xml(&header(), &[], &[r], 2995);
        assert!(xml.contains("<r_ord>1</r_ord>"));
        assert!(xml.contains("<r_amount>29.95</r_amount>"));
        assert!(xml.contains("<r_total>29.95</r_total>"));
    }
}
