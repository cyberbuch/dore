(() => {
    const dict = {
        bg: {
            eyebrow: "Dioxus 0.7 · SurrealDB · едно приложение",
            hero_title: "Онлайн магазин, който работи за вас",
            hero_lead:
                "Пълен електронен магазин с плащания, доставки, фактури и одиторски файл към НАП — на български и английски, в светла и тъмна тема.",
            cta_github: "Виж проекта",
            cta_features: "Какво включва",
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
            stack_title: "Технологии",
            footer: "DoShop — демо проект за електронна търговия. Валута: евро (€).",
        },
        en: {
            eyebrow: "Dioxus 0.7 · SurrealDB · one application",
            hero_title: "An online store that works for you",
            hero_lead:
                "A complete e-commerce app with payments, shipping, invoices and a NAP audit file — in Bulgarian and English, light and dark theme.",
            cta_github: "View the project",
            cta_features: "What's inside",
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
            stack_title: "Tech stack",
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
