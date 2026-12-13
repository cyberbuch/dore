(() => {
    const dict = {
        bg: {
            nav_flow: "Поток",
            nav_admin: "Админ",
            nav_plugins: "Плъгини",
            eyebrow: "Dioxus 0.7 · SurrealDB · едно приложение",
            hero_title: "Онлайн магазин, който работи за вас",
            hero_lead:
                "Пълен електронен магазин с плащания, доставки, фактури и одиторски файл към НАП — на български и английски, в светла и тъмна тема.",
            cta_github: "Виж проекта",
            cta_features: "Какво включва",
            flow_title: "Поток на поръчката",
            flow_1_t: "Каталог и количка",
            flow_1: "Продукти по категории, търсене и филтри; количката се пази в браузъра.",
            flow_2_t: "Поръчка и адрес",
            flow_2: "Плащане по карта (Stripe / Paysera / Airwallex) с резервация на наличността.",
            flow_3_t: "Доставка",
            flow_3: "Товарителница при Еконт, Speedy или BoxNow с номер за проследяване и статус.",
            flow_4_t: "Фактура и НАП",
            flow_4: "Фактура с ЕИК/ДДС номер и одиторски XML файл по Наредба Н-18.",
            features_title: "Какво включва",
            f_i18n_t: "Български и английски",
            f_i18n: "Цялата витрина и администрация на два езика, с преводи от един речник.",
            f_theme_t: "Светла и тъмна тема",
            f_theme: "Темите са модули — премествате пресета, а не компонентите.",
            f_pay_t: "Плащания като плъгини",
            f_pay: "Stripe (Checkout), Paysera (карта и банкови връзки, callback) и Airwallex.",
            f_ship_t: "Доставки като плъгини",
            f_ship: "Еконт (XML API), Speedy (JSON API) и BoxNow (шкафове) — товарителници, статус и отказ.",
            f_oss_t: "OSS и ДДС в ЕС",
            f_oss: "VIES валидация и фактура с нулево ДДС (обратно начисляне) за чуждестранни фирми.",
            f_nap_t: "НАП и фактури",
            f_nap: "Одиторски файл по Наредба Н-18 и фактури с ЕИК/ДДС номер по чл. 52о.",
            admin_title: "Контролен панел",
            admin_lead: "Администраторът управлява целия магазин от един панел:",
            admin_1: "Табло с показатели — поръчки, приходи, ниски наличности, последни поръчки.",
            admin_2: "Продукти, категории и купони; снимките се качват в Cloudflare R2.",
            admin_3: "Поръчки със смяна на статус, куриерски товарителници, статус и отказ.",
            admin_4: "Настройки на куриерите, плащанията, пощата и OSS — всичко в базата.",
            admin_5: "Генератор на одиторски XML файл за НАП и справка по държави за OSS.",
            plugins_title: "Плъгини",
            plugins_lead: "Всички външни интеграции са плъгини, които се включват по желание:",
            th_plugin: "Плъгин",
            th_type: "Тип",
            th_details: "Детайли",
            type_pay: "Плащане",
            type_ship: "Доставка",
            type_tax: "Данъчен",
            p_stripe: "Checkout (хоствана страница), webhook с подпис, валута евро.",
            p_paysera: "Checkout Classic: карти и банкови връзки, callback със статус, тестов режим.",
            p_airwallex: "Payment Links, пясъчница и продукция.",
            p_econt: "XML API — товарителница, статус, отказ; тестова и продукционна среда.",
            p_speedy: "JSON API — товарителница, статус по пратка, отказ.",
            p_boxnow: "Шкафове — заявка за доставка, отказ; статус по webhook.",
            p_oss: "Продажби извън България, VIES валидация, нулево ДДС за ЕС фирми.",
            fiscal_title: "Фискалност, ДДС и валута",
            f_nap_t: "Одиторски файл за НАП",
            f_nap: "По Наредба Н-18 електронният магазин подава XML дневник — отделно от физическия касов апарат.",
            f_inv_t: "Фактури с ЕИК",
            f_inv: "Юридически лица въвеждат име, ЕИК (с контролна цифра) и данъчен номер при ДДС.",
            f_eur_t: "Валута — евро",
            f_eur: "България е в еврозоната от 2026 г. — цените са в евро, без конвертиране.",
            stack_title: "Технологии и стартиране",
            stack_note:
                "Приложението работи на порт 8091, SurrealDB на 8002. Ключовете на Stripe, Paysera и пощата се задават в средата или в админ панела.",
            footer: "DoShop — демо проект за електронна търговия. Валута: евро (€).",
        },
        en: {
            nav_flow: "Flow",
            nav_admin: "Admin",
            nav_plugins: "Plugins",
            eyebrow: "Dioxus 0.7 · SurrealDB · one application",
            hero_title: "An online store that works for you",
            hero_lead:
                "A complete e-commerce app with payments, shipping, invoices and a NAP audit file — in Bulgarian and English, light and dark theme.",
            cta_github: "View the project",
            cta_features: "What's inside",
            flow_title: "Order flow",
            flow_1_t: "Catalog and cart",
            flow_1: "Products by category, search and filters; the cart lives in the browser.",
            flow_2_t: "Order and address",
            flow_2: "Card payment (Stripe / Paysera / Airwallex) with stock reservation.",
            flow_3_t: "Shipping",
            flow_3: "Waybill via Econt, Speedy or BoxNow with tracking number and status.",
            flow_4_t: "Invoice and NAP",
            flow_4: "Invoice with EIK/VAT number and an XML audit file under Ordinance N-18.",
            features_title: "What's inside",
            f_i18n_t: "Bulgarian and English",
            f_i18n: "The whole storefront and admin in two languages from a single dictionary.",
            f_theme_t: "Light and dark theme",
            f_theme: "Themes are modules — swap the preset, not the components.",
            f_pay_t: "Payments as plugins",
            f_pay: "Stripe (Checkout), Paysera (cards and bank links, callback) and Airwallex.",
            f_ship_t: "Shipping as plugins",
            f_ship: "Econt (XML API), Speedy (JSON API) and BoxNow (lockers) — waybills, status and cancel.",
            f_oss_t: "OSS and EU VAT",
            f_oss: "VIES validation and a zero-rated invoice (reverse charge) for foreign companies.",
            f_nap_t: "NAP and invoices",
            f_nap: "Audit file under Ordinance N-18 and invoices with EIK/VAT number per art. 52o.",
            admin_title: "Admin panel",
            admin_lead: "The administrator runs the whole shop from one panel:",
            admin_1: "Dashboard with metrics — orders, revenue, low stock, recent orders.",
            admin_2: "Products, categories and coupons; images are uploaded to Cloudflare R2.",
            admin_3: "Orders with status changes, courier waybills, status and cancel.",
            admin_4: "Courier, payment, mail and OSS settings — all in the database.",
            admin_5: "NAP audit XML generator and an OSS report by country.",
            plugins_title: "Plugins",
            plugins_lead: "All external integrations are plugins you enable on demand:",
            th_plugin: "Plugin",
            th_type: "Type",
            th_details: "Details",
            type_pay: "Payment",
            type_ship: "Shipping",
            type_tax: "Tax",
            p_stripe: "Checkout (hosted page), signed webhook, euro currency.",
            p_paysera: "Checkout Classic: cards and bank links, status callback, test mode.",
            p_airwallex: "Payment Links, sandbox and production.",
            p_econt: "XML API — waybill, status, cancel; test and production environments.",
            p_speedy: "JSON API — waybill, parcel status, cancel.",
            p_boxnow: "Lockers — delivery request, cancel; webhook status.",
            p_oss: "Sales outside Bulgaria, VIES validation, zero VAT for EU companies.",
            fiscal_title: "Fiscal, VAT and currency",
            f_nap_t: "NAP audit file",
            f_nap: "Under Ordinance N-18 an e-shop submits an XML journal — separate from a physical cash register.",
            f_inv_t: "Invoices with EIK",
            f_inv: "Legal entities enter name, EIK (checksum-validated) and VAT number when VAT-registered.",
            f_eur_t: "Currency — euro",
            f_eur: "Bulgaria is in the eurozone since 2026 — prices are in euro, no conversion.",
            stack_title: "Tech stack and running",
            stack_note:
                "The app runs on port 8091, SurrealDB on 8002. Stripe, Paysera and mail keys come from the environment or the admin panel.",
            footer: "DoShop — a demo e-commerce project. Currency: euro (€).",
        },
    };

    const storedLang = localStorage.getItem("doshop_lang") || "bg";
    const storedTheme = localStorage.getItem("doshop_theme") || "light";
    let lang = storedLang;

    const apply = () => {
        document.documentElement.lang = lang;
        document.querySelectorAll("[data-i18n]").forEach((el) => {
            const key = el.getAttribute("data-i18n");
            if (dict[lang][key]) el.textContent = dict[lang][key];
        });
        document.getElementById("lang-toggle").textContent = lang === "bg" ? "EN" : "BG";
        localStorage.setItem("doshop_lang", lang);
    };

    document.documentElement.setAttribute("data-theme", storedTheme);
    document.getElementById("theme-toggle").addEventListener("click", () => {
        const current = document.documentElement.getAttribute("data-theme") === "dark" ? "light" : "dark";
        document.documentElement.setAttribute("data-theme", current);
        localStorage.setItem("doshop_theme", current);
    });
    document.getElementById("lang-toggle").addEventListener("click", () => {
        lang = lang === "bg" ? "en" : "bg";
        apply();
    });
    apply();
})();
