//! Плъгин Econt — XML API (товарителница, статус, отказ).
//!
//! Заявките са HTTP POST с XML тяло към:
//!   - товарителници: /e-econt/xml_parcel_import2.php
//!   - справки/статуси: /e-econt/xml_service_tool.php
//! Тестова система: demo.econt.com. Настройките се четат от базата
//! (EcontSettings), не от env.

use crate::models::Order;
use crate::pages::admin_api::{EcontSettings, EcontShipment, EcontStatus};

const PROD_PARCEL_URL: &str = "http://www.econt.com/e-econt/xml_parcel_import2.php";
const TEST_PARCEL_URL: &str = "http://demo.econt.com/e-econt/xml_parcel_import2.php";
const PROD_SERVICE_URL: &str = "http://www.econt.com/e-econt/xml_service_tool.php";
const TEST_SERVICE_URL: &str = "http://demo.econt.com/e-econt/xml_service_tool.php";

fn parcel_url(s: &EcontSettings) -> &'static str {
    if s.test_mode {
        TEST_PARCEL_URL
    } else {
        PROD_PARCEL_URL
    }
}

fn service_url(s: &EcontSettings) -> &'static str {
    if s.test_mode {
        TEST_SERVICE_URL
    } else {
        PROD_SERVICE_URL
    }
}

fn esc(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

async fn post_xml(url: &str, xml: &str) -> Result<String, String> {
    let response = reqwest::Client::new()
        .post(url)
        .header("Content-Type", "text/xml")
        .body(xml.to_string())
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("econt: заявката не стигна до {}: {}", url, e);
            "err.econt_request"
        })?;
    if !response.status().is_success() {
        tracing::warn!("econt: HTTP {} от {}", response.status(), url);
        return Err("err.econt_request".into());
    }
    response.text().await.map_err(|_| "err.econt_request".to_string())
}

/// Тества креденшъла — тегли профила на клиента от Еконт.
pub async fn test_connection(s: &EcontSettings) -> Result<String, String> {
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <request><client><username>{}</username><password>{}</password></client>\
         <request_type>profile</request_type></request>",
        esc(&s.username),
        esc(&s.password)
    );
    let body = post_xml(service_url(s), &xml).await?;
    if tag_value(&body, "client_info").is_none() {
        tracing::warn!("econt: неуспешна автентикация (отговор без client_info)");
        return Err("err.econt_auth".into());
    }
    let name = section_value(&body, "client_info", "name").unwrap_or_default();
    let key_word = section_value(&body, "client_info", "key_word").unwrap_or_default();
    Ok(if name.is_empty() { key_word } else { name })
}

/// Създава товарителница за поръчка и връща нейния номер.
pub async fn create_shipment(s: &EcontSettings, order: &Order) -> Result<EcontShipment, String> {
    let xml = build_create_xml(s, order)?;
    let body = post_xml(parcel_url(s), &xml).await?;
    parse_create_response(&body)
}

fn build_create_xml(s: &EcontSettings, order: &Order) -> Result<String, String> {
    let receiver = order
        .address
        .as_ref()
        .ok_or_else(|| "err.econt_no_address".to_string())?;

    let today = crate::models::now_iso_utc();
    let send_date = &today[..10.min(today.len())];
    let items = if order.lines.is_empty() {
        1
    } else {
        order.lines.iter().map(|l| l.quantity).sum::<i64>().max(1)
    };
    let description = format!("Поръчка {} — {} бр.", order.code, items);

    let mut x = String::new();
    x.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<parcels>");
    x.push_str(
        "<system><validate>0</validate><response_type>XML</response_type>\
         <only_calculate>0</only_calculate><process_all_parcels>1</process_all_parcels></system>",
    );
    x.push_str(&format!(
        "<client><username>{}</username><password>{}</password></client>",
        esc(&s.username),
        esc(&s.password)
    ));
    x.push_str("<loadings><row>");

    x.push_str("<sender><country_code>BGR</country_code>");
    if !s.sender_office_code.trim().is_empty() {
        x.push_str(&format!(
            "<office_code>{}</office_code>",
            esc(s.sender_office_code.trim())
        ));
    } else {
        x.push_str(&format!(
            "<city>{}</city><post_code>{}</post_code><street>{}</street>",
            esc(&s.sender_city),
            esc(&s.sender_post_code),
            esc(&s.sender_address)
        ));
    }
    x.push_str(&format!(
        "<name>{}</name><e-mail>{}</e-mail><phone_num>{}</phone_num>",
        esc(&s.sender_name),
        esc(&s.sender_email),
        esc(&s.sender_phone)
    ));
    x.push_str("</sender>");

    let (street_name, street_num) = split_street(&receiver.street);
    x.push_str("<receiver><country_code>BGR</country_code>");
    x.push_str(&format!(
        "<city>{}</city><name>{}</name><street>{}</street><street_num>{}</street_num><phone_num>{}</phone_num>",
        esc(&receiver.city),
        esc(&receiver.name),
        esc(&street_name),
        esc(&street_num),
        esc(&receiver.phone)
    ));
    x.push_str("</receiver>");

    if s.payment_key_word.trim().is_empty() {
        x.push_str("<payment><side>S</side><method>cash</method></payment>");
    } else {
        x.push_str(&format!(
            "<payment><side>S</side><method>credit</method><key_word>{}</key_word></payment>",
            esc(s.payment_key_word.trim())
        ));
    }

    x.push_str("<shipment>");
    x.push_str("<shipment_type>PACK</shipment_type>");
    x.push_str(&format!("<description>{}</description>", esc(&description)));
    x.push_str("<pack_count>1</pack_count>");
    x.push_str("<tariff_sub_code>OFFICE_DOOR</tariff_sub_code>");
    x.push_str(&format!("<weight>{}</weight>", esc(s.default_weight.trim())));
    x.push_str(&format!("<send_date>{}</send_date>", esc(send_date)));
    x.push_str("<size_under_60cm>1</size_under_60cm>");
    x.push_str(&format!("<order_num>{}</order_num>", esc(&order.code)));
    x.push_str("</shipment>");

    x.push_str("</row></loadings></parcels>");
    Ok(x)
}

fn parse_create_response(body: &str) -> Result<EcontShipment, String> {
    let loading_num = tag_value(body, "loading_num").unwrap_or_default();
    if loading_num.is_empty() {
        let error = tag_value(body, "error").unwrap_or_default();
        let code = tag_value(body, "error_code").unwrap_or_default();
        tracing::warn!("econt: товарителницата не е създадена: [{}] {}", code, error);
        return Err("err.econt_error".into());
    }
    let pdf_url = tag_value(body, "pdf_url")
        .filter(|v| !v.is_empty())
        .or_else(|| {
            tag_value(body, "blank_yes")
                .map(|v| strip_cdata(&v))
                .filter(|v| !v.is_empty())
        })
        .unwrap_or_default();
    Ok(EcontShipment {
        loading_num,
        pdf_url,
        total: section_value(body, "loading_price", "total").unwrap_or_default(),
        currency: section_value(body, "loading_price", "currency").unwrap_or_default(),
        delivery_date: tag_value(body, "delivery_date").unwrap_or_default(),
    })
}

/// Тегли текущия статус на товарителница.
pub async fn track(s: &EcontSettings, loading_num: &str) -> Result<EcontStatus, String> {
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <request><client><username>{}</username><password>{}</password></client>\
         <request_type>shipments</request_type>\
         <shipments full_tracking=\"ON\"><num>{}</num></shipments></request>",
        esc(&s.username),
        esc(&s.password),
        esc(loading_num)
    );
    let body = post_xml(service_url(s), &xml).await?;
    let num = tag_value(&body, "loading_num").unwrap_or_default();
    if num.is_empty() {
        return Err("err.econt_not_found".into());
    }
    Ok(EcontStatus {
        loading_num: num,
        short_status: tag_value(&body, "short_delivery_status").unwrap_or_default(),
        status_step: tag_value(&body, "delivery_status_step").unwrap_or_default(),
        expected_day: tag_value(&body, "expected_delivery_day").unwrap_or_default(),
    })
}

/// Отказва заявка за пратка (по номер на товарителница).
pub async fn cancel(s: &EcontSettings, loading_num: &str) -> Result<(), String> {
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <request><client><username>{}</username><password>{}</password></client>\
         <request_type>cancel_shipments</request_type>\
         <cancel_shipments><num>{}</num></cancel_shipments></request>",
        esc(&s.username),
        esc(&s.password),
        esc(loading_num)
    );
    let body = post_xml(service_url(s), &xml).await?;
    let success = section_value(&body, "cancel_shipments", "success").unwrap_or_default();
    if success == "1" {
        Ok(())
    } else {
        let error = section_value(&body, "cancel_shipments", "error").unwrap_or_default();
        tracing::warn!("econt: отказът на {} не успя: {}", loading_num, error);
        Err("err.econt_error".into())
    }
}

fn strip_cdata(value: &str) -> String {
    let trimmed = value.trim();
    trimmed
        .strip_prefix("<![CDATA[")
        .and_then(|rest| rest.strip_suffix("]]>"))
        .map(|inner| inner.trim().to_string())
        .unwrap_or_else(|| trimmed.to_string())
}

/// Разделя свободния адрес на име на улица и номер („ул. Витоша 10“ →
/// „Витоша“, „10“). Еконт иска двете полета поотделно.
fn split_street(raw: &str) -> (String, String) {
    let mut name = raw.trim();
    for prefix in [
        "ул. ", "ул.", "Ул. ", "Ул.", "бул. ", "бул.", "Бул. ", "Бул.", "ж.к. ",
    ] {
        if let Some(rest) = name.strip_prefix(prefix) {
            name = rest.trim_start();
            break;
        }
    }
    let split_at = name
        .char_indices()
        .rev()
        .find(|(_, c)| !c.is_ascii_digit())
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(0);
    let (street, num) = name.split_at(split_at);
    (street.trim().to_string(), num.trim().to_string())
}

fn tag_value(xml: &str, name: &str) -> Option<String> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let start = xml.find(&open)? + open.len();
    let end = start + xml[start..].find(&close)?;
    Some(xml[start..end].trim().to_string())
}

fn section_value(xml: &str, section: &str, tag: &str) -> Option<String> {
    let open = format!("<{section}>");
    let close = format!("</{section}>");
    let start = xml.find(&open)? + open.len();
    let end = start + xml[start..].find(&close)?;
    tag_value(&xml[start..end], tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_street_name_and_number() {
        assert_eq!(split_street("ул. Витоша 10"), ("Витоша".into(), "10".into()));
        assert_eq!(split_street("бул. Варна 3"), ("Варна".into(), "3".into()));
        assert_eq!(split_street("Несебър 12"), ("Несебър".into(), "12".into()));
        assert_eq!(split_street("Централна"), ("Централна".into(), "".into()));
    }

    #[test]
    fn escapes_xml_specials() {
        assert_eq!(esc("a&b<c>\"'"), "a&amp;b&lt;c&gt;&quot;&apos;");
    }

    #[test]
    fn extracts_tags_and_sections() {
        let xml = "<response><result><e><loading_num>1000000000160</loading_num>\
                   <loading_price><total>10.05</total><currency>€</currency></loading_price>\
                   <error></error></e></result></response>";
        assert_eq!(
            tag_value(xml, "loading_num").as_deref(),
            Some("1000000000160")
        );
        assert_eq!(
            section_value(xml, "loading_price", "total").as_deref(),
            Some("10.05")
        );
        assert_eq!(tag_value(xml, "missing"), None);
    }

    #[test]
    fn parses_successful_creation() {
        let body = "<response><result><e><loading_id>2008090000064</loading_id>\
                   <loading_num>1000000000160</loading_num><delivery_date>2026-12-15</delivery_date>\
                   <loading_price><total>6.71</total><currency>EUR</currency></loading_price>\
                   <pdf_url></pdf_url><error></error></e></result>\
                   <pdf><blank_yes><![CDATA[http://pdf.example/blank]]></blank_yes></pdf></response>";
        let shipment = parse_create_response(body).expect("товарителница");
        assert_eq!(shipment.loading_num, "1000000000160");
        assert_eq!(shipment.total, "6.71");
        assert_eq!(shipment.pdf_url, "http://pdf.example/blank");
    }

    #[test]
    fn parses_failed_creation() {
        let body = "<response><result><e><loading_num></loading_num>\
                   <error>Invalid address</error><error_code>123</error_code></e></result></response>";
        assert_eq!(parse_create_response(body), Err("err.econt_error".to_string()));
    }
}
