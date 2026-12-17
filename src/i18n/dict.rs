//! Единствен източник на ключове и преводи — BG и EN се дефинират заедно,
//! така че нов ключ винаги има и двата превода.

macro_rules! translations {
    ($($key:literal => { bg: $bg:literal, en: $en:literal }),* $(,)?) => {
        pub const KEYS: &[&str] = &[$($key),*];

        pub fn bg(key: &str) -> Option<&'static str> {
            match key {
                $($key => Some($bg),)*
                _ => None,
            }
        }

        pub fn en(key: &str) -> Option<&'static str> {
            match key {
                $($key => Some($en),)*
                _ => None,
            }
        }
    };
}

translations! {
    // Навигация
    "nav.home" => { bg: "Начало", en: "Home" },
    "nav.login" => { bg: "Вход", en: "Sign in" },
    "nav.register" => { bg: "Регистрация", en: "Create account" },
    "nav.logout" => { bg: "Изход", en: "Sign out" },
    "nav.catalog" => { bg: "Продукти", en: "Products" },

    // Общи
    "common.loading" => { bg: "Зареждане…", en: "Loading…" },
    "common.save" => { bg: "Запази", en: "Save" },
    "common.cancel" => { bg: "Отказ", en: "Cancel" },
    "common.delete" => { bg: "Изтрий", en: "Delete" },
    "common.edit" => { bg: "Редакция", en: "Edit" },
    "common.close" => { bg: "Затвори", en: "Close" },
    "common.view" => { bg: "Преглед", en: "View" },
    "common.confirm" => { bg: "Потвърди", en: "Confirm" },
    "common.language" => { bg: "Език", en: "Language" },
    "common.theme" => { bg: "Тема", en: "Theme" },
    "common.theme.light" => { bg: "Светла", en: "Light" },
    "common.theme.dark" => { bg: "Тъмна", en: "Dark" },
    "common.not_found.title" => { bg: "Страницата не е намерена", en: "Page not found" },
    "common.not_found.text" => {
        bg: "Грешен адрес или страницата е преместена.",
        en: "Wrong address or the page has moved."
    },
    "common.not_found.back" => { bg: "Към началото", en: "Back to home" },

    // Вход / регистрация
    "auth.login.title" => { bg: "Вход в DoShop", en: "Sign in to DoShop" },
    "auth.login.sub" => {
        bg: "Влезте, за да пазарувате и да следите поръчките си.",
        en: "Sign in to shop and track your orders."
    },
    "auth.register.title" => { bg: "Създайте акаунт", en: "Create your account" },
    "auth.register.sub" => {
        bg: "Един имейл и парола — и сте готови.",
        en: "Just an email and a password."
    },
    "auth.email" => { bg: "Имейл", en: "Email" },
    "auth.password" => { bg: "Парола", en: "Password" },
    "auth.name" => { bg: "Име (по желание)", en: "Name (optional)" },
    "auth.confirm_password" => { bg: "Повторете паролата", en: "Repeat password" },
    "auth.login.action" => { bg: "Вход", en: "Sign in" },
    "auth.login.busy" => { bg: "Влизане…", en: "Signing in…" },
    "auth.register.action" => { bg: "Регистрация", en: "Create account" },
    "auth.register.busy" => { bg: "Създаване…", en: "Creating…" },
    "auth.no_account" => { bg: "Нямате акаунт?", en: "No account?" },
    "auth.have_account" => { bg: "Вече имате акаунт?", en: "Already have an account?" },

    // Грешки (сървърът връща ключове err.*)
    "err.not_authenticated" => {
        bg: "Трябва да влезете в профила си.",
        en: "Please sign in."
    },
    "err.session_invalid" => {
        bg: "Сесията е невалидна или изтекла — моля, влезте отново.",
        en: "Your session is invalid or expired — please sign in again."
    },
    "err.account_disabled" => { bg: "Акаунтът е деактивиран.", en: "This account is disabled." },
    "err.invalid_credentials" => { bg: "Грешен имейл или парола.", en: "Wrong email or password." },
    "err.email_taken" => {
        bg: "Този имейл вече е регистриран.",
        en: "This email is already registered."
    },
    "err.user_not_found" => { bg: "Потребителят не е намерен.", en: "User not found." },
    "err.forbidden" => { bg: "Нямате права за това действие.", en: "You do not have permission." },
    "err.invalid_email" => { bg: "Невалиден имейл адрес.", en: "Invalid email address." },
    "err.password_short" => {
        bg: "Паролата трябва да е поне 6 знака.",
        en: "Password must be at least 6 characters."
    },
    "err.password_mismatch" => { bg: "Паролите не съвпадат.", en: "Passwords do not match." },
    "err.too_many_attempts" => {
        bg: "Твърде много опити. Моля, опитайте по-късно.",
        en: "Too many attempts. Please try again later."
    },
    "err.validation" => { bg: "Моля, поправете отбелязаните полета.", en: "Please fix the highlighted fields." },
    "err.sms_not_configured" => {
        bg: "SMS шлюзът не е конфигуриран.",
        en: "SMS gateway is not configured."
    },
    "err.sms_no_phone" => { bg: "Няма телефон за SMS.", en: "No phone number for SMS." },
    "err.sms_test_failed" => { bg: "Тестовото SMS не беше изпратено.", en: "Test SMS was not sent." },
    "err.generic" => {
        bg: "Нещо се обърка. Опитайте отново.",
        en: "Something went wrong. Please try again."
    },
    "err.image_type" => {
        bg: "Позволени са JPG, PNG, WebP, AVIF и GIF.",
        en: "Only JPG, PNG, WebP, AVIF and GIF are allowed."
    },
    "err.image_too_large" => {
        bg: "Изображението е по-голямо от 5 MB.",
        en: "The image is larger than 5 MB."
    },
    "err.image_data" => {
        bg: "Файлът не може да бъде прочетен.",
        en: "The file could not be read."
    },
    "err.image_upload" => {
        bg: "Качването в R2 не успя. Опитайте отново.",
        en: "Upload to R2 failed. Please try again."
    },
    "err.smtp_port" => {
        bg: "Невалиден SMTP порт.",
        en: "Invalid SMTP port."
    },
    "err.smtp_test_failed" => {
        bg: "Тестовото писмо не беше изпратено. Проверете настройките.",
        en: "Test email was not sent. Check the settings."
    },
    "err.plugin_not_enabled" => {
        bg: "Плъгинът не е активиран — включете го в Настройки.",
        en: "The plugin is not enabled — turn it on in Settings."
    },
    "err.plugin_not_configured" => {
        bg: "Плъгинът няма попълнени креденшъли.",
        en: "The plugin has no credentials."
    },
    "err.plugin_incomplete" => {
        bg: "Попълнете всички задължителни полета на плъгина.",
        en: "Fill in all required plugin fields."
    },
    "err.econt_request" => {
        bg: "Заявката към Еконт не беше изпълнена. Опитайте отново.",
        en: "The Econt request failed. Please retry."
    },
    "err.econt_auth" => {
        bg: "Неуспешно удостоверяване с Еконт — проверете потребител и парола.",
        en: "Econt authentication failed — check username and password."
    },
    "err.econt_not_found" => {
        bg: "Товарителницата не е намерена в Еконт.",
        en: "Waybill not found in Econt."
    },
    "err.econt_not_created" => {
        bg: "За тази поръчка няма създадена товарителница.",
        en: "No waybill has been created for this order."
    },
    "err.econt_no_address" => {
        bg: "Поръчката няма адрес за доставка.",
        en: "The order has no delivery address."
    },
    "err.econt_error" => {
        bg: "Еконт отхвърли заявката — вижте логовете за детайли.",
        en: "Econt rejected the request — check the logs for details."
    },
    "err.plugin_no_address" => {
        bg: "Поръчката няма адрес за доставка.",
        en: "The order has no delivery address."
    },
    "err.speedy_request" => {
        bg: "Заявката към Speedy не беше изпълнена. Опитайте отново.",
        en: "The Speedy request failed. Please retry."
    },
    "err.speedy_auth" => {
        bg: "Неуспешно удостоверяване с Speedy — проверете потребител и парола.",
        en: "Speedy authentication failed — check username and password."
    },
    "err.speedy_error" => {
        bg: "Speedy отхвърли заявката — вижте логовете за детайли.",
        en: "Speedy rejected the request — check the logs for details."
    },
    "err.speedy_not_found" => {
        bg: "Пратката не е намерена в Speedy.",
        en: "Parcel not found in Speedy."
    },
    "err.speedy_not_created" => {
        bg: "За тази поръчка няма създадена товарителница.",
        en: "No waybill has been created for this order."
    },
    "err.speedy_service" => {
        bg: "Неверен код на услуга (serviceId).",
        en: "Invalid service id (serviceId)."
    },
    "err.speedy_weight" => {
        bg: "Неверно тегло по подразбиране.",
        en: "Invalid default weight."
    },
    "err.speedy_office" => {
        bg: "Неверен код на офис за отдалечане.",
        en: "Invalid drop-off office id."
    },
    "err.boxnow_request" => {
        bg: "Заявката към BoxNow не беше изпълнена. Опитайте отново.",
        en: "The BoxNow request failed. Please retry."
    },
    "err.boxnow_auth" => {
        bg: "Неуспешно удостоверяване с BoxNow — проверете Client ID и Client Secret.",
        en: "BoxNow authentication failed — check Client ID and Client Secret."
    },
    "err.boxnow_error" => {
        bg: "BoxNow отхвърли заявката — вижте логовете за детайли.",
        en: "BoxNow rejected the request — check the logs for details."
    },
    "err.boxnow_not_created" => {
        bg: "За тази поръчка няма създадена товарителница.",
        en: "No waybill has been created for this order."
    },
    "err.payment_disabled" => {
        bg: "Този начин на плащане не е активиран.",
        en: "This payment method is not enabled."
    },
    "err.payment_unknown" => {
        bg: "Непознат начин на плащане.",
        en: "Unknown payment method."
    },
    "err.paysera_request" => {
        bg: "Заявката към Paysera не беше изпълнена. Опитайте отново.",
        en: "The Paysera request failed. Please retry."
    },
    "err.paysera_auth" => {
        bg: "Неуспешно удостоверяване с Paysera — проверете идентификатора и паролата на проекта.",
        en: "Paysera authentication failed — check the project ID and password."
    },
    "err.paysera_error" => {
        bg: "Paysera отхвърли заявката — вижте логовете за детайли.",
        en: "Paysera rejected the request — check the logs for details."
    },
    "err.paysera_callback" => {
        bg: "Невалиден подпис на callback от Paysera.",
        en: "Invalid Paysera callback signature."
    },
    "err.airwallex_request" => {
        bg: "Заявката към Airwallex не беше изпълнена. Опитайте отново.",
        en: "The Airwallex request failed. Please retry."
    },
    "err.airwallex_auth" => {
        bg: "Неуспешно удостоверяване с Airwallex — проверете API ключа и client id.",
        en: "Airwallex authentication failed — check the API key and client id."
    },
    "err.ai_not_configured" => {
        bg: "AI не е конфигуриран — въведете API ключ в Настройки → AI.",
        en: "AI is not configured — enter an API key under Settings → AI."
    },
    "err.ai_request" => {
        bg: "Заявката към AI не беше изпълнена. Опитайте отново.",
        en: "The AI request failed. Please retry."
    },
    "err.ai_document_empty" => {
        bg: "Файлът е празен.",
        en: "The file is empty."
    },
    "err.ai_document_too_large" => {
        bg: "Документът е по-голям от 10 MB.",
        en: "The document is larger than 10 MB."
    },
    "err.ai_document_type" => {
        bg: "Поддържат се снимки (JPG, PNG, WebP) и PDF.",
        en: "Images (JPG, PNG, WebP) and PDF are supported."
    },
    "err.ai_document_data" => {
        bg: "Файлът не може да бъде прочетен.",
        en: "The file could not be read."
    },
    "err.ai_error" => {
        bg: "AI отхвърли заявката — вижте логовете за детайли.",
        en: "The AI provider rejected the request — check the logs for details."
    },
    "err.airwallex_error" => {
        bg: "Airwallex отхвърли заявката — вижте логовете за детайли.",
        en: "Airwallex rejected the request — check the logs for details."
    },
    "err.boxnow_weight" => {
        bg: "Неверно тегло по подразбиране.",
        en: "Invalid default weight."
    },
    "err.order_not_found" => { bg: "Поръчката не е намерена.", en: "Order not found." },
    "err.r2_not_configured" => {
        bg: "R2 не е конфигуриран — попълнете настройките в Админ → Настройки.",
        en: "R2 is not configured — fill in the settings under Admin → Settings."
    },
    "err.r2_incomplete" => {
        bg: "Попълнете всички R2 полета (или оставете всички празни).",
        en: "Fill in all R2 fields (or leave them all empty)."
    },

    // Начална страница
    "home.title" => { bg: "DoShop — онлайн магазин", en: "DoShop — online store" },
    "home.description" => {
        bg: "DoShop — електронен магазин с плащания, доставки, фактури и одиторски файл към НАП.",
        en: "DoShop — online store with payments, delivery, invoices and an audit file for the NAP."
    },
    "home.hero.title" => {
        bg: "Онлайн магазин, който работи за вас",
        en: "An online store that works for you"
    },
    "home.signed_in_as" => { bg: "Влязохте като", en: "Signed in as" },
    "home.hero.sub" => {
        bg: "Каталог, количка и плащане в един бинарник — бързо, на български и на английски, в светла и тъмна тема.",
        en: "Catalog, cart and checkout in one binary — fast, in Bulgarian and English, in light and dark themes."
    },
    "home.hero.cta_catalog" => { bg: "Разгледай продуктите", en: "Browse products" },
    "home.hero.cta_login" => { bg: "Вход / Регистрация", en: "Sign in / Register" },
    "home.features.title" => { bg: "Какво следва", en: "What is next" },
    "home.feature.catalog.title" => { bg: "Каталог", en: "Catalog" },
    "home.feature.catalog.text" => {
        bg: "Категории, продукти, търсене, филтри и странициране.",
        en: "Categories, products, search, filters and pagination."
    },
    "home.feature.checkout.title" => { bg: "Количка и поръчка", en: "Cart and checkout" },
    "home.feature.checkout.text" => {
        bg: "Количка в браузъра, купони и серверна проверка на наличността.",
        en: "Browser cart, coupons and server-side stock checks."
    },
    "home.feature.payments.title" => { bg: "Плащания", en: "Payments" },
    "home.feature.payments.text" => {
        bg: "Stripe PaymentIntent и webhook със сверка на подписа.",
        en: "Stripe PaymentIntent and signature-verified webhook."
    },
    "home.feature.account.title" => { bg: "Профил и поръчки", en: "Account and orders" },
    "home.feature.account.text" => {
        bg: "Адреси, желани продукти, история и анулации.",
        en: "Addresses, wishlist, history and cancellations."
    },

    // Футър
    "footer.tagline" => {
        bg: "DoShop — демонстрационен електронен магазин на Dioxus и SurrealDB.",
        en: "DoShop — a demo e-commerce store built with Dioxus and SurrealDB."
    },
    "footer.navigation" => { bg: "Навигация", en: "Navigation" },

    // Каталог
    "catalog.title" => { bg: "Продукти", en: "Products" },
    "catalog.found" => { bg: "Намерени", en: "Found" },
    "catalog.filters" => { bg: "Филтри", en: "Filters" },
    "catalog.clear" => { bg: "Изчисти", en: "Clear" },
    "catalog.search" => { bg: "Търсене", en: "Search" },
    "catalog.search_ph" => { bg: "Търсене на продукти…", en: "Search products…" },
    "catalog.category" => { bg: "Категория", en: "Category" },
    "catalog.all_categories" => { bg: "Всички категории", en: "All categories" },
    "catalog.price" => { bg: "Цена", en: "Price" },
    "catalog.price_from" => { bg: "От", en: "From" },
    "catalog.price_to" => { bg: "До", en: "To" },
    "catalog.variants" => { bg: "Варианти", en: "Variants" },
    "catalog.all_variants" => { bg: "Всички варианти", en: "All variants" },
    "catalog.sort" => { bg: "Подреждане", en: "Sort by" },
    "catalog.sort_default" => { bg: "По подразбиране", en: "Default" },
    "catalog.sort_price_asc" => { bg: "Цена: ниска към висока", en: "Price: low to high" },
    "catalog.sort_price_desc" => { bg: "Цена: висока към ниска", en: "Price: high to low" },
    "catalog.sort_newest" => { bg: "Най-нови", en: "Newest first" },
    "catalog.sort_name_asc" => { bg: "Име: А–Я", en: "Name: A–Z" },
    "catalog.sort_name_desc" => { bg: "Име: Я–А", en: "Name: Z–A" },
    "catalog.empty_title" => { bg: "Няма намерени продукти", en: "No products found" },
    "catalog.empty_text" => {
        bg: "Опитайте с други филтри или търсене.",
        en: "Try adjusting your filters or search."
    },
    "catalog.back" => { bg: "Обратно към продуктите", en: "Back to products" },
    "catalog.not_found" => { bg: "Продуктът не е намерен", en: "Product not found" },
    "catalog.no_description" => { bg: "Няма описание.", en: "No description available." },
    "catalog.reviews_unit" => { bg: "рецензии", en: "reviews" },
    "catalog.stock.in" => { bg: "Налично", en: "In stock" },
    "catalog.stock.low" => { bg: "Малко наличност", en: "Low stock" },
    "catalog.stock.out" => { bg: "Изчерпано", en: "Out of stock" },
    "catalog.add" => { bg: "В количката", en: "Add to cart" },
    "product.label_title" => { bg: "Етикет и спецификация", en: "Label & specifications" },
    "product.variant" => { bg: "Вариант", en: "Variant" },
    "product.variant_out" => { bg: "Изчерпан", en: "Out of stock" },

    // Навигация/количка
    "nav.cart" => { bg: "Количка", en: "Cart" },
    "cart.title" => { bg: "Количка", en: "Shopping cart" },
    "cart.item" => { bg: "артикул", en: "item" },
    "cart.items_unit" => { bg: "артикула", en: "items" },
    "cart.each" => { bg: "по", en: "each" },
    "cart.save_later" => { bg: "Запази за по-късно", en: "Save for later" },
    "cart.saved_title" => { bg: "Запазено за по-късно", en: "Saved for later" },
    "cart.move_to_cart" => { bg: "Върни в количката", en: "Move to cart" },
    "cart.remove" => { bg: "Премахни", en: "Remove" },
    "cart.empty_title" => { bg: "Количката ви е празна", en: "Your cart is empty" },
    "cart.empty_text" => {
        bg: "Добавете продукти, за да започнете.",
        en: "Add some items to get started."
    },
    "cart.browse" => { bg: "Разгледай продуктите", en: "Browse products" },
    "cart.subtotal" => { bg: "Междинна сума", en: "Subtotal" },
    "cart.shipping" => { bg: "Доставка", en: "Shipping" },
    "cart.shipping_free" => { bg: "Безплатна", en: "Free" },
    "cart.total" => { bg: "Общо", en: "Total" },
    "cart.free_hint" => {
        bg: "Добавете още {amount} за безплатна доставка.",
        en: "Add {amount} more for free shipping."
    },
    "cart.checkout" => { bg: "Към поръчка", en: "Proceed to checkout" },
    "cart.continue" => { bg: "Продължи пазаруването", en: "Continue shopping" },

    // Сървърни грешки ( Porъчка/купони )
    "err.coupon_invalid" => { bg: "Невалиден или изтекъл купон.", en: "Invalid or expired coupon." },
    "err.coupon_expired" => { bg: "Купонът е изтекъл.", en: "This coupon has expired." },
    "err.coupon_max_usage" => {
        bg: "Купонът е изчерпан (максимален брой употреби).",
        en: "This coupon has reached its usage limit."
    },
    "err.coupon_min_order" => {
        bg: "Поръчката не достига минималната сума за този купон.",
        en: "The order does not reach the minimum amount for this coupon."
    },
    "err.cart_empty" => { bg: "Количката е празна.", en: "Your cart is empty." },
    "err.order_lines_limit" => {
        bg: "Поръчката може да съдържа най-много 5 различни продукта.",
        en: "An order can contain at most 5 different products."
    },
    "err.invalid_quantity" => { bg: "Невалидно количество.", en: "Invalid quantity." },
    "err.product_not_found" => { bg: "Продуктът вече не е наличен.", en: "Product no longer exists." },
    "err.insufficient_stock" => {
        bg: "Някой от продуктите няма достатъчна наличност — проверете количката.",
        en: "Some items do not have enough stock — please review your cart."
    },

    // Checkout
    "checkout.title" => { bg: "Поръчка", en: "Checkout" },
    "checkout.login_required" => {
        bg: "За да завършите поръчката, моля, влезте в профила си.",
        en: "Please sign in to finish your order."
    },
    "checkout.email" => { bg: "Имейл", en: "Email" },
    "checkout.accept_terms" => {
        bg: "Приемам",
        en: "I accept the"
    },
    "err.terms_required" => {
        bg: "Трябва да приемете Общите условия, за да направите поръчка.",
        en: "You must accept the Terms to place an order."
    },
    "consent.text" => {
        bg: "Използваме бисквитки, за да работи магазинът и да подобряваме услугата.",
        en: "We use cookies to run the shop and improve our service."
    },
    "consent.accept" => { bg: "Приемам всички", en: "Accept all" },
    "consent.necessary" => { bg: "Само задължителните", en: "Necessary only" },
    "footer.terms" => { bg: "Общи условия", en: "Terms" },
    "footer.privacy" => { bg: "Поверителност", en: "Privacy" },
    "terms.title" => { bg: "Общи условия", en: "Terms & Conditions" },
    "terms.p1" => {
        bg: "Настоящите общи условия уреждат отношенията между оператора на онлайн магазина DoShop и потребителите при ползване на магазина и извършване на покупки.",
        en: "These terms govern the relationship between the DoShop online store operator and users when using the store and making purchases."
    },
    "terms.p2" => {
        bg: "Поръчка се счита за направена след потвърждаване от магазина и успешно плащане (или при плащане при доставка — при потвърждаване). Цените са в евро с включен ДДС.",
        en: "An order is considered placed after confirmation by the store and successful payment (or, for cash on delivery, upon confirmation). Prices are in euro including VAT."
    },
    "terms.p3" => {
        bg: "Доставката се извършва с куриер до посочения адрес или до автоматизиран шкаф. Срокът е до 5 работни дни след плащането.",
        en: "Delivery is by courier to the given address or to a parcel locker, within 5 business days after payment."
    },
    "terms.p4" => {
        bg: "Можете да връщете продукт в 14-дневен срок съгласно Закона за защита на потребителите, при запазена опаковка и ненарушен търговски вид.",
        en: "You may return a product within 14 days under the Consumer Protection Act, with packaging intact and in resalable condition."
    },
    "privacy.title" => { bg: "Политика за поверителност", en: "Privacy Policy" },
    "privacy.p1" => {
        bg: "Обработваме личните ви данни (име, адрес, телефон, имейл) единствено за изпълнение на поръчката, фактуриране и връзка с вас — съгласно Регламент (ЕС) 2016/679 (GDPR).",
        en: "We process your personal data (name, address, phone, email) solely to fulfil your order, invoice it and contact you — under Regulation (EU) 2016/679 (GDPR)."
    },
    "privacy.p2" => {
        bg: "Данните се пазят в базата на магазина и не се предоставят на трети лица, освен на куриерската фирма за доставка и счетоводството при фактуриране.",
        en: "Data is stored in the shop database and is not shared with third parties except the courier for delivery and accounting for invoicing."
    },
    "privacy.p3" => {
        bg: "Използваме минимален набор бисквитки: сесия за вход, предпочитания за тема/език и вашия избор за съгласие. Можете да ги изтриете от браузъра по всяко време.",
        en: "We use a minimal set of cookies: login session, theme/language preferences and your consent choice. You can delete them from your browser at any time."
    },
    "privacy.p4" => {
        bg: "Имате право на достъп, коригиране и изтриване на личните си данни („право да бъдеш забравен“). За упражняване на правата пишете ни на имейла от футъра.",
        en: "You have the right to access, rectify and erase your personal data. To exercise your rights, email us at the address in the footer."
    },
    "checkout.go_login" => { bg: "Вход", en: "Sign in" },
    "checkout.address_title" => { bg: "Адрес за доставка", en: "Delivery address" },
    "checkout.name" => { bg: "Име", en: "Name" },
    "checkout.phone" => { bg: "Телефон", en: "Phone" },
    "checkout.street" => { bg: "Улица и номер", en: "Street and number" },
    "checkout.city" => { bg: "Град", en: "City" },
    "checkout.country" => { bg: "Държава", en: "Country" },
    "checkout.address_hint" => {
        bg: "Адресът се запазва само за тази поръчка.",
        en: "The address is stored only for this order."
    },
    "checkout.coupon_title" => { bg: "Купон", en: "Coupon" },
    "checkout.coupon_ph" => { bg: "Код на купон", en: "Coupon code" },
    "checkout.apply" => { bg: "Приложи", en: "Apply" },
    "checkout.coupon_ok" => { bg: "Купонът е приложен.", en: "Coupon applied." },
    "checkout.discount" => { bg: "Отстъпка", en: "Discount" },
    "checkout.summary" => { bg: "Обобщение", en: "Summary" },
    "checkout.lines" => { bg: "Продукти", en: "Items" },
    "checkout.place_order" => { bg: "Направи поръчката", en: "Place order" },
    "checkout.placing" => { bg: "Изпращане…", en: "Placing…" },
    "checkout.stock_conflict" => {
        bg: "Някой от продуктите вече няма достатъчна наличност. Прегледайте количката и опитайте отново.",
        en: "Some items no longer have enough stock. Please review your cart and try again."
    },
    "checkout.address_validation" => {
        bg: "Моля, попълнете всички полета на адреса.",
        en: "Please fill in all address fields."
    },

    // Поръчка
    "orders.title" => { bg: "Поръчка", en: "Order" },
    "orders.not_found" => { bg: "Поръчката не е намерена.", en: "Order not found." },
    "orders.code" => { bg: "Номер", en: "Number" },
    "orders.status" => { bg: "Статус", en: "Status" },
    "orders.date" => { bg: "Дата", en: "Date" },
    "orders.product" => { bg: "Продукт", en: "Product" },
    "orders.qty" => { bg: "К-во", en: "Qty" },
    "orders.unit_price" => { bg: "Ед. цена", en: "Unit price" },
    "orders.line_total" => { bg: "Сума", en: "Line total" },
    "orders.subtotal" => { bg: "Междинна сума", en: "Subtotal" },
    "orders.discount" => { bg: "Отстъпка", en: "Discount" },
    "orders.shipping" => { bg: "Доставка", en: "Shipping" },
    "orders.total" => { bg: "Общо", en: "Total" },
    "orders.coupon" => { bg: "Купон", en: "Coupon" },
    "orders.address" => { bg: "Адрес за доставка", en: "Delivery address" },
    "orders.pending_banner" => {
        bg: "Поръчката е приета и чака плащане.",
        en: "The order has been placed and is waiting for payment."
    },
    "orders.back_products" => { bg: "Към продуктите", en: "Back to products" },
    "orders.status.new" => { bg: "Нова", en: "New" },
    "orders.status.pending_payment" => { bg: "Чака плащане", en: "Pending payment" },
    "orders.status.paid" => { bg: "Платена", en: "Paid" },
    "orders.status.in_progress" => { bg: "Обработва се", en: "In progress" },
    "orders.status.done" => { bg: "Изпълнена", en: "Done" },
    "orders.status.cancelled" => { bg: "Отменена", en: "Cancelled" },
    "orders.status.payment_failed" => { bg: "Провалено плащане", en: "Payment failed" },

    // Админ
    "admin.nav.title" => { bg: "Админ", en: "Admin" },
    "admin.nav.products" => { bg: "Продукти", en: "Products" },
    "admin.nav.categories" => { bg: "Категории", en: "Categories" },
    "admin.nav.coupons" => { bg: "Купони", en: "Coupons" },
    "admin.nav.orders" => { bg: "Поръчки", en: "Orders" },
    "admin.nav.customers" => { bg: "Клиенти", en: "Customers" },
    "admin.nav.reviews" => { bg: "Ревюта", en: "Reviews" },
    "admin.reviews.title" => { bg: "Модерация на ревюта", en: "Review moderation" },
    "admin.reviews.filter_pending" => { bg: "Чакащи", en: "Pending" },
    "admin.reviews.filter_approved" => { bg: "Одобрени", en: "Approved" },
    "admin.reviews.filter_all" => { bg: "Всички", en: "All" },
    "admin.reviews.product" => { bg: "Продукт", en: "Product" },
    "admin.reviews.author" => { bg: "Автор", en: "Author" },
    "admin.reviews.rating" => { bg: "Оценка", en: "Rating" },
    "admin.reviews.comment" => { bg: "Коментар", en: "Comment" },
    "admin.reviews.status" => { bg: "Статус", en: "Status" },
    "admin.reviews.approved" => { bg: "Одобрено", en: "Approved" },
    "admin.reviews.pending" => { bg: "Чакащо", en: "Pending" },
    "admin.reviews.approve" => { bg: "Одобри", en: "Approve" },
    "admin.reviews.unapprove" => { bg: "Отмени одобрение", en: "Unapprove" },
    "admin.reviews.delete_title" => { bg: "Изтриване на ревю", en: "Delete review" },
    "admin.reviews.delete_text" => {
        bg: "Ревюто ще бъде изтрито завинаги и оценката на продукта ще се преизчисли.",
        en: "The review will be permanently deleted and the product rating recalculated."
    },
    "reviews.verified" => { bg: "Потвърдена покупка", en: "Verified purchase" },
    "admin.customers.title" => { bg: "Клиенти", en: "Customers" },
    "admin.customers.orders_btn" => { bg: "Поръчки", en: "Orders" },
    "admin.customers.note_btn" => { bg: "Бележка", en: "Note" },
    "admin.customers.note_title" => { bg: "Бележка за клиента", en: "Customer note" },
    "admin.customers.note_label" => { bg: "Бележка (само за админ)", en: "Note (admin only)" },
    "admin.customers.note_saved" => { bg: "Бележката е запазена.", en: "Note saved." },
    "admin.customers.orders_title" => { bg: "Поръчки на", en: "Orders of" },
    "admin.customers.no_orders" => { bg: "Този клиент още няма поръчки.", en: "This customer has no orders yet." },
    "admin.customers.col_code" => { bg: "Код", en: "Code" },
    "admin.customers.col_status" => { bg: "Статус", en: "Status" },
    "admin.customers.col_total" => { bg: "Сума", en: "Total" },
    "admin.customers.col_date" => { bg: "Дата", en: "Date" },
    "admin.customers.search_ph" => { bg: "Търсене по имейл или име…", en: "Search by email or name…" },
    "admin.customers.email" => { bg: "Имейл", en: "Email" },
    "admin.customers.name" => { bg: "Име", en: "Name" },
    "admin.customers.role" => { bg: "Роля", en: "Role" },
    "admin.customers.status" => { bg: "Статус", en: "Status" },
    "admin.customers.orders" => { bg: "Поръчки", en: "Orders" },
    "admin.customers.spent" => { bg: "Похарчено", en: "Spent" },
    "admin.customers.last_order" => { bg: "Последна поръчка", en: "Last order" },
    "admin.customers.page" => { bg: "Страница", en: "Page" },
    "admin.customers.ban" => { bg: "Блокирай", en: "Ban" },
    "admin.customers.activate" => { bg: "Активирай", en: "Activate" },
    "admin.customers.ban_title" => { bg: "Блокиране на клиент", en: "Ban customer" },
    "admin.customers.ban_text" => {
        bg: "Клиентът ще бъде блокиран и всичките му сесии ще бъдат прекратени.",
        en: "The customer will be blocked and all their sessions revoked."
    },
    "admin.customers.activate_title" => { bg: "Активиране на клиент", en: "Activate customer" },
    "admin.customers.activate_text" => { bg: "Клиентът отново ще може да влиза и да поръчва.", en: "The customer will be able to sign in and order again." },
    "admin.customers.must_change" => { bg: "Смяна на парола", en: "Must change pw" },
    "err.cannot_modify_self" => {
        bg: "Не можете да променяте собствения си акаунт.",
        en: "You cannot modify your own account."
    },
    "admin.new" => { bg: "Нов", en: "New" },
    "common.yes" => { bg: "Да", en: "Yes" },
    "common.no" => { bg: "Не", en: "No" },
    "admin.products.title" => { bg: "Продукти", en: "Products" },
    "admin.products.name" => { bg: "Име", en: "Name" },
    "admin.products.code" => { bg: "Код", en: "Code" },
    "admin.products.description" => { bg: "Описание", en: "Description" },
    "admin.products.price" => { bg: "Цена", en: "Price" },
    "admin.products.price_eur" => { bg: "Цена (€)", en: "Price (€)" },
    "admin.products.stock" => { bg: "Наличност", en: "Stock" },
    "admin.products.variants" => { bg: "Варианти (размер/цвят)", en: "Variants (size/color)" },
    "admin.products.variants_hint" => {
        bg: "Празно = продуктът няма варианти. Цената е незадължителна — празно наследява цената на продукта.",
        en: "Empty = no variants. Price is optional — empty inherits the product price."
    },
    "admin.products.variant_name" => { bg: "Име (42, XL…)", en: "Name (42, XL…)" },
    "admin.products.variant_price" => { bg: "Цена €", en: "Price €" },
    "admin.products.variant_stock" => { bg: "Наличност", en: "Stock" },
    "admin.products.add_variant" => { bg: "+ Добави вариант", en: "+ Add variant" },
    "admin.products.export_csv" => { bg: "Експорт CSV", en: "Export CSV" },
    "admin.products.import_csv" => { bg: "Импорт CSV", en: "Import CSV" },
    "admin.products.selected" => { bg: "избрани", en: "selected" },
    "admin.products.bulk_activate" => { bg: "Активирай", en: "Activate" },
    "admin.products.bulk_deactivate" => { bg: "Деактивирай", en: "Deactivate" },
    "admin.products.bulk_delete" => { bg: "Изтрий", en: "Delete" },
    "admin.products.csv_created" => { bg: "създадени", en: "created" },
    "admin.products.csv_updated" => { bg: "обновени", en: "updated" },
    "admin.products.csv_errors" => { bg: "грешки", en: "errors" },
    "admin.orders.selected" => { bg: "избрани", en: "selected" },
    "admin.orders.bulk_pick_status" => { bg: "Избери статус…", en: "Pick status…" },
    "admin.orders.bulk_apply" => { bg: "Приложи", en: "Apply" },
    "admin.orders.bulk_done" => { bg: "Променени поръчки", en: "Orders changed" },
    "admin.orders.manual_title" => { bg: "Ръчна поръчка", en: "Manual order" },
    "admin.orders.manual_hint" => {
        bg: "Телефонна поръчка от името на клиент — наличността се списва веднага.",
        en: "Phone order on behalf of a customer — stock is deducted immediately."
    },
    "admin.orders.manual_customer" => { bg: "Клиент", en: "Customer" },
    "admin.orders.manual_selected" => { bg: "Избран", en: "Selected" },
    "admin.orders.manual_product" => { bg: "Добави продукт", en: "Add product" },
    "admin.orders.manual_lines" => { bg: "Позиции", en: "Lines" },
    "admin.orders.manual_no_lines" => { bg: "Няма добавени позиции.", en: "No lines added." },
    "admin.orders.manual_name" => { bg: "Име за доставка", en: "Delivery name" },
    "admin.orders.manual_phone" => { bg: "Телефон", en: "Phone" },
    "admin.orders.manual_street" => { bg: "Адрес", en: "Street" },
    "admin.orders.manual_city" => { bg: "Град", en: "City" },
    "admin.orders.manual_create" => { bg: "Създай поръчка", en: "Create order" },
    "admin.orders.manual_created" => {
        bg: "Поръчката е създадена.",
        en: "Order created."
    },
    "admin.integrations.api_title" => { bg: "REST API ключове", en: "REST API keys" },
    "admin.integrations.api_hint" => {
        bg: "Ключове за публичния REST API (/api/v1/products, /api/v1/orders) — за ERP и складови интеграции.",
        en: "Keys for the public REST API (/api/v1/products, /api/v1/orders) — for ERP and warehouse integrations."
    },
    "admin.integrations.api_created_once" => {
        bg: "Пълният ключ (показва се само веднъж — запазете го):",
        en: "The full key (shown only once — save it):"
    },
    "admin.integrations.api_name" => { bg: "Име", en: "Name" },
    "admin.integrations.api_create" => { bg: "Създай ключ", en: "Create key" },
    "admin.integrations.api_prefix" => { bg: "Ключ", en: "Key" },
    "admin.integrations.api_last_used" => { bg: "Последна употреба", en: "Last used" },
    "admin.integrations.api_never" => { bg: "никога", en: "never" },
    "admin.integrations.api_active" => { bg: "активен", en: "active" },
    "admin.integrations.api_revoked" => { bg: "анулиран", en: "revoked" },
    "admin.integrations.api_revoke" => { bg: "Анулирай", en: "Revoke" },
    "admin.integrations.api_revoked_notice" => { bg: "Ключът е анулиран.", en: "Key revoked." },
    "admin.integrations.wh_title" => { bg: "Изходящи webhooks", en: "Outgoing webhooks" },
    "admin.integrations.wh_hint" => {
        bg: "Signed POST (X-DoShop-Signature: sha256=…) при събития на поръчки — за ERP/склад.",
        en: "Signed POST (X-DoShop-Signature: sha256=…) on order events — for ERP/warehouse."
    },
    "admin.integrations.wh_url" => { bg: "URL", en: "URL" },
    "admin.integrations.wh_secret" => { bg: "Таен ключ (HMAC)", en: "Secret (HMAC)" },
    "admin.integrations.wh_events" => { bg: "Събития", en: "Events" },
    "admin.integrations.wh_saved" => { bg: "Webhook-ът е запазен.", en: "Webhook saved." },
    "admin.integrations.wh_test_sent" => {
        bg: "Тестовото събитие е на опашката.",
        en: "Test event queued."
    },
    "admin.integrations.wh_test" => { bg: "Тест", en: "Test" },
    "admin.integrations.wh_deleted" => { bg: "Webhook-ът е изтрит.", en: "Webhook deleted." },
    "admin.marketing.title" => { bg: "Email маркетинг", en: "Email marketing" },
    "admin.marketing.hint" => {
        bg: "Newsletter до всички активни потребители — тези, изключили събитието в „Известия“, не го получават.",
        en: "Newsletter to all active users — those who disabled the event in Notifications will not receive it."
    },
    "admin.marketing.subject" => { bg: "Тема", en: "Subject" },
    "admin.marketing.body" => { bg: "Съобщение", en: "Message" },
    "admin.marketing.send" => { bg: "Изпрати до всички", en: "Send to all" },
    "admin.marketing.sent" => { bg: "Обработени получатели", en: "Recipients processed" },
    "admin.sms.title" => { bg: "SMS известия", en: "SMS notifications" },
    "admin.sms.hint" => {
        bg: "SMS при статус на доставка и други събития — през универсален HTTP шлюз (POST JSON: from, to, text).",
        en: "SMS on delivery status and other events — through a generic HTTP gateway (POST JSON: from, to, text)."
    },
    "admin.sms.enabled" => { bg: "Включен", en: "Enabled" },
    "admin.sms.url" => { bg: "URL на шлюза", en: "Gateway URL" },
    "admin.sms.key" => { bg: "API ключ (Bearer)", en: "API key (Bearer)" },
    "admin.sms.sender" => { bg: "Подател (sender ID)", en: "Sender ID" },
    "admin.sms.test_to" => { bg: "Тестов номер", en: "Test number" },
    "err.too_many_items" => { bg: "Твърде много избрани елементи.", en: "Too many selected items." },
    "err.csv_empty" => { bg: "CSV файлът е празен.", en: "The CSV file is empty." },
    "err.csv_header" => { bg: "Липсва заглавен ред с code,name в CSV.", en: "CSV header must contain code,name." },
    "err.csv_too_many" => { bg: "CSV е над 5000 реда.", en: "CSV has more than 5000 rows." },
    "admin.products.category" => { bg: "Категория", en: "Category" },
    "admin.products.active" => { bg: "Активен", en: "Active" },
    "admin.products.images" => { bg: "Изображения", en: "Images" },
    "admin.products.images_hint" => {
        bg: "Снимките се качват в Cloudflare R2: JPG, PNG, WebP, AVIF или GIF до 5 MB.",
        en: "Images are uploaded to Cloudflare R2: JPG, PNG, WebP, AVIF or GIF up to 5 MB."
    },
    "admin.products.uploading" => { bg: "Качване…", en: "Uploading…" },
    "admin.products.remove_image" => {
        bg: "Премахни изображението",
        en: "Remove image"
    },
    "admin.products.new_title" => { bg: "Нов продукт", en: "New product" },
    "admin.products.edit_title" => { bg: "Редакция на продукт", en: "Edit product" },
    "admin.products.delete_title" => { bg: "Изтриване на продукт", en: "Delete product" },
    "admin.products.delete_text" => {
        bg: "Продуктът ще бъде изтрит заедно с наличността и резервациите му. Потвърждавате ли?",
        en: "The product will be deleted with its stock and reservations. Continue?"
    },
    "admin.categories.title" => { bg: "Категории", en: "Categories" },
    "admin.categories.name" => { bg: "Име", en: "Name" },
    "admin.categories.slug" => { bg: "Слъг", en: "Slug" },
    "admin.categories.new_title" => { bg: "Нова категория", en: "New category" },
    "admin.categories.edit_title" => { bg: "Редакция на категория", en: "Edit category" },
    "admin.categories.delete_title" => { bg: "Изтриване на категория", en: "Delete category" },
    "admin.categories.delete_text" => {
        bg: "Продуктите в категорията ще останат без категория. Потвърждавате ли?",
        en: "Products in this category will become uncategorized. Continue?"
    },
    "admin.coupons.title" => { bg: "Купони", en: "Coupons" },
    "admin.coupons.code" => { bg: "Код", en: "Code" },
    "admin.coupons.type" => { bg: "Тип", en: "Type" },
    "admin.coupons.percentage" => { bg: "Процент", en: "Percentage" },
    "admin.coupons.fixed" => { bg: "Фиксирана сума", en: "Fixed amount" },
    "admin.coupons.value" => { bg: "Стойност", en: "Value" },
    "admin.coupons.min_order" => { bg: "Мин. поръчка", en: "Min order" },
    "admin.coupons.min_eur" => { bg: "Мин. поръчка (€)", en: "Min order (€)" },
    "admin.coupons.max_usage" => { bg: "Макс. употреби (0 = без лимит)", en: "Max usage (0 = unlimited)" },
    "admin.coupons.usage" => { bg: "Употреби", en: "Usage" },
    "admin.coupons.expires" => { bg: "Валиден до", en: "Expires" },
    "admin.coupons.expires_hint" => { bg: "Валиден до", en: "Valid until" },
    "admin.coupons.kind" => { bg: "Вид промоция", en: "Promo kind" },
    "admin.coupons.kind_standard" => { bg: "Стандартен", en: "Standard" },
    "admin.coupons.kind_bogo" => { bg: "Купи X вземи Y", en: "Buy X get Y" },
    "admin.coupons.auto_apply" => { bg: "Автоприложим (без код)", en: "Auto-applied (no code)" },
    "admin.coupons.auto_hint" => {
        bg: "Вкл. „отстъпка над праг“ — прилага се автоматично при поръчка, без код.",
        en: "Including “spend-threshold” discounts — applied automatically at checkout, no code needed."
    },
    "admin.coupons.buy_product" => { bg: "Купи продукт", en: "Buy product" },
    "admin.coupons.buy_qty" => { bg: "Купи брой", en: "Buy qty" },
    "admin.coupons.get_product" => { bg: "Вземи продукт", en: "Get product" },
    "admin.coupons.get_qty" => { bg: "Вземи брой", en: "Get qty" },
    "admin.coupons.new_title" => { bg: "Нов купон", en: "New coupon" },
    "admin.coupons.delete_title" => { bg: "Изтриване на купон", en: "Delete coupon" },
    "admin.coupons.delete_text" => {
        bg: "Купонът няма повече да може да се ползва. Потвърждавате ли?",
        en: "This coupon will no longer be usable. Continue?"
    },
    "admin.orders.title" => { bg: "Поръчки", en: "Orders" },
    "admin.orders.change_status" => { bg: "Смяна на статус", en: "Change status" },
    "err.invalid_status" => { bg: "Невалиден статус на поръчка.", en: "Invalid order status." },
    "err.invalid_transition" => {
        bg: "Този преход на статус не е позволен.",
        en: "This status transition is not allowed."
    },

    // Данни за фактура / фактури
    "checkout.invoice_data" => { bg: "Данни за фактура", en: "Invoice details" },
    "checkout.individual" => { bg: "Физическо лице", en: "Individual" },
    "checkout.legal" => { bg: "Юридическо лице", en: "Legal entity" },
    "checkout.company_name" => { bg: "Име на фирмата", en: "Company name" },
    "checkout.eik" => { bg: "ЕИК", en: "Company ID (EIK)" },
    "checkout.buyer_country" => { bg: "Държава на регистрация", en: "Country of registration" },
    "checkout.vat_number" => { bg: "Данъчен номер (ДДС)", en: "VAT number" },
    "checkout.vat_eu" => {
        bg: "ДДС номер (VAT, с код на държавата)",
        en: "VAT number (with country code)"
    },
    "checkout.vies_check" => { bg: "Провери в VIES", en: "Check in VIES" },
    "checkout.vies_valid" => { bg: "VIES: валиден —", en: "VIES: valid —" },
    "checkout.vies_invalid" => {
        bg: "VIES: номерът не е валиден — ще начислим ДДС по България.",
        en: "VIES: invalid number — Bulgarian VAT will be charged."
    },
    "checkout.vat_hint" => {
        bg: "Данъчният номер се попълва само ако сте регистриран по ДДС.",
        en: "Fill in the VAT number only if you are VAT-registered."
    },
    "checkout.individual_note" => {
        bg: "Физическите лица получават само поръчка — фактура се издава на юридически лица.",
        en: "Individuals get an order only — invoices are issued to legal entities."
    },
    "err.company_required" => {
        bg: "Моля, попълнете име на фирма и ЕИК.",
        en: "Please fill in the company name and EIK."
    },
    "err.eik_required" => { bg: "ЕИК е задължителен.", en: "EIK is required." },
    "err.eik_invalid" => { bg: "ЕИК трябва да е 9 или 13 цифри.", en: "EIK must be 9 or 13 digits." },
    "err.eik_checksum" => {
        bg: "Невалиден ЕИК — грешна контролна цифра.",
        en: "Invalid EIK — checksum mismatch."
    },
    "err.vat_invalid" => {
        bg: "Невалиден данъчен номер (напр. BG123456789).",
        en: "Invalid VAT number (e.g. BG123456789)."
    },
    "err.vat_required" => {
        bg: "ДДС номерът е задължителен за чуждестранна фирма.",
        en: "VAT number is required for a foreign company."
    },
    "err.vies_request" => {
        bg: "Проверката в VIES не можа да се извърши. Опитайте отново.",
        en: "The VIES check could not be completed. Please retry."
    },
    "err.vies_invalid" => {
        bg: "ДДС номерът не е валиден в VIES — фактурата не може да е с нулево ДДС.",
        en: "The VAT number is not valid in VIES — the invoice cannot be zero-rated."
    },
    "err.oss_not_enabled" => {
        bg: "Продажби извън България не са активирани (OSS плъгин).",
        en: "Sales outside Bulgaria are not enabled (OSS plugin)."
    },
    "err.invoice_not_yet" => {
        bg: "Фактура се издава след плащане на поръчката.",
        en: "The invoice is issued after the order is paid."
    },
    "err.invoice_individual" => {
        bg: "Фактура се издава само на юридически лица.",
        en: "Invoices are issued to legal entities only."
    },
    "invoice.title" => { bg: "Фактура", en: "Invoice" },
    "invoice.number" => { bg: "Номер", en: "Number" },
    "invoice.vat_date" => {
        bg: "Дата на данъчното събитие (VAT дата)",
        en: "Tax event date (VAT date)"
    },
    "invoice.doc_title" => { bg: "ФАКТУРА", en: "INVOICE" },
    "invoice.buyer" => { bg: "Получател", en: "Bill to" },
    "invoice.unit_net" => { bg: "Ед. цена (без ДДС)", en: "Unit (net)" },
    "invoice.vat_rate" => { bg: "ДДС %", en: "VAT %" },
    "invoice.net" => { bg: "Сума без ДДС", en: "Net" },
    "invoice.vat" => { bg: "ДДС", en: "VAT" },
    "invoice.gross" => { bg: "Сума с ДДС", en: "Gross" },
    "invoice.open" => { bg: "Отвори фактурата", en: "Open invoice" },
    "invoice.issue" => { bg: "Издай фактура", en: "Issue invoice" },
    "invoice.not_found" => { bg: "Фактурата не е намерена.", en: "Invoice not found." },
    "invoice.print" => { bg: "Печат", en: "Print" },
    "invoice.back_order" => { bg: "Към поръчката", en: "Back to order" },
    "invoice.none" => { bg: "Няма издадена фактура.", en: "No invoice issued." },
    "orders.buyer" => { bg: "Данни на купувача", en: "Buyer details" },

    // Настройки на магазина (админ)
    "admin.nav.dashboard" => { bg: "Табло", en: "Dashboard" },
    "admin.nav.settings" => { bg: "Настройки", en: "Settings" },
    "admin.dashboard.title" => { bg: "Контролен панел", en: "Control panel" },
    "admin.dashboard.orders_total" => { bg: "Поръчки общо", en: "Orders total" },
    "admin.dashboard.orders_today" => { bg: "Поръчки днес", en: "Orders today" },
    "admin.dashboard.orders_pending" => { bg: "Чакат плащане", en: "Pending payment" },
    "admin.dashboard.revenue" => { bg: "Приходи", en: "Revenue" },
    "admin.dashboard.conversion" => { bg: "Конверсия", en: "Conversion" },
    "admin.dashboard.products" => { bg: "Продукти", en: "Products" },
    "admin.dashboard.low_stock" => { bg: "Ниска наличност", en: "Low stock" },
    "admin.dashboard.recent_orders" => { bg: "Последни поръчки", en: "Recent orders" },
    "admin.dashboard.charts_title" => {
        bg: "Поръчки и приходи (30 дни)",
        en: "Orders and revenue (30 days)"
    },
    "admin.dashboard.chart_orders" => { bg: "Поръчки по дни", en: "Orders per day" },
    "admin.dashboard.chart_revenue" => { bg: "Приходи по дни", en: "Revenue per day" },
    "admin.dashboard.top_products" => { bg: "Топ продукти", en: "Top products" },
    "admin.dashboard.top_product" => { bg: "Продукт", en: "Product" },
    "admin.dashboard.top_qty" => { bg: "Брой", en: "Qty" },
    "admin.dashboard.top_revenue" => { bg: "Приход", en: "Revenue" },
    "admin.dashboard.no_orders" => { bg: "Все още няма поръчки.", en: "No orders yet." },
    "admin.dashboard.no_low_stock" => {
        bg: "Всички продукти са с достатъчна наличност.",
        en: "All products have sufficient stock."
    },
    "admin.nav.nap" => { bg: "НАП файл", en: "NAP file" },
    "admin.nav.audit" => { bg: "Действия", en: "Audit log" },
    "admin.audit.title" => { bg: "Действия в админката", en: "Admin actions" },
    "admin.audit.hint" => {
        bg: "Кой какво е променил в админката — нови роли, настройки, ключове.",
        en: "Who changed what in the admin area — roles, settings, keys."
    },
    "admin.audit.action" => { bg: "Действие", en: "Action" },
    "admin.audit.target" => { bg: "Цел", en: "Target" },
    "admin.audit.details" => { bg: "Детайли", en: "Details" },
    "admin.nav.warehouses" => { bg: "Складове", en: "Warehouses" },
    "admin.warehouses.title" => { bg: "Складове", en: "Warehouses" },
    "admin.warehouses.hint" => {
        bg: "Наличностите се водят по склад; поръчките се поемат от един склад наведнъж.",
        en: "Stock is tracked per warehouse; orders are fulfilled from a single warehouse."
    },
    "admin.warehouses.list" => { bg: "Списък складове", en: "Warehouse list" },
    "admin.warehouses.name" => { bg: "Име", en: "Name" },
    "admin.warehouses.default" => { bg: "по подразбиране", en: "default" },
    "admin.warehouses.create" => { bg: "Създай склад", en: "Create warehouse" },
    "admin.warehouses.transfer" => { bg: "Трансфер", en: "Transfer" },
    "admin.warehouses.transfer_done" => { bg: "Трансферът е направен.", en: "Transfer done." },
    "admin.warehouses.from" => { bg: "От склад", en: "From warehouse" },
    "admin.warehouses.to" => { bg: "Към склад", en: "To warehouse" },
    "admin.warehouses.pick" => { bg: "— избери —", en: "— pick —" },
    "admin.warehouses.product" => { bg: "Продукт", en: "Product" },
    "admin.warehouses.variant" => { bg: "Вариант", en: "Variant" },
    "admin.warehouses.no_variant" => { bg: "без вариант", en: "no variant" },
    "admin.warehouses.levels" => { bg: "Наличности по складове", en: "Stock levels" },
    "admin.warehouses.recent" => { bg: "Последни трансфери", en: "Recent transfers" },
    "admin.fx.title" => { bg: "Валута на продажбата", en: "Sales currency" },
    "admin.fx.hint" => {
        bg: "Записите са в евро; витрината показва избраната валута по дневния ЕЦБ курс. Надценката покрива валутния риск (комерсиален курс).",
        en: "Records are in euro; the storefront shows the chosen currency at the daily ECB rate. The markup covers currency risk (commercial rate)."
    },
    "admin.fx.secondary" => { bg: "Втора валута (показване)", en: "Second currency (display)" },
    "admin.fx.secondary_off" => { bg: "изключена", en: "off" },
    "admin.fx.secondary_hint" => {
        bg: "Цените се показват и в тази валута — напр. USD/CHF като запас, ако нещата тръгнат на зле в еврозоната.",
        en: "Prices are also shown in this currency — e.g. USD/CHF as a hedge if things go badly in the eurozone."
    },
    "admin.fx.currency" => { bg: "Валута", en: "Currency" },
    "admin.fx.markup" => { bg: "Надценка за риск (%)", en: "Risk markup (%)" },
    "admin.fx.rate_now" => { bg: "Текущ продажeн курс (1 EUR)", en: "Current sale rate (1 EUR)" },
    "admin.fx.import" => { bg: "Зареди ЕЦБ курсове", en: "Load ECB rates" },
    "admin.fx.import_done" => { bg: "Заредени курсове", en: "Rates loaded" },
    "invoice.fx_rate" => { bg: "Курс", en: "Rate" },
    "invoice.fx_ecb" => { bg: "ЕЦБ", en: "ECB" },
    "invoice.fx_eur" => { bg: "Сума в евро", en: "Amount in euro" },
    "admin.backup.title" => { bg: "Резервни копия", en: "Backups" },
    "admin.backup.hint" => {
        bg: "Пълен JSON дъмп на всички таблици — в Cloudflare R2 (папка backups/) или локално.",
        en: "Full JSON dump of all tables — to Cloudflare R2 (backups/ folder) or locally."
    },
    "admin.backup.run" => { bg: "Направи backup в R2", en: "Make R2 backup" },
    "admin.2fa.title" => { bg: "2FA (еднократни кодове)", en: "2FA (one-time codes)" },
    "admin.2fa.hint" => {
        bg: "TOTP код от приложение (Google Authenticator и др.) при вход. Задайте секрета и потвърдете с код.",
        en: "TOTP code from an app (Google Authenticator etc.) at sign-in. Set a secret and confirm with a code."
    },
    "admin.2fa.status" => { bg: "Състояние", en: "Status" },
    "admin.2fa.on" => { bg: "включена", en: "enabled" },
    "admin.2fa.off" => { bg: "изключена", en: "disabled" },
    "admin.2fa.start" => { bg: "Включи 2FA", en: "Enable 2FA" },
    "admin.2fa.secret" => { bg: "Секрет (въведете ръчно)", en: "Secret (enter manually)" },
    "admin.2fa.scan_hint" => { bg: "Въведете секрета в приложението и потвърдете с 6-цифрения код.", en: "Enter the secret in the app and confirm with the 6-digit code." },
    "admin.2fa.code" => { bg: "Еднократен код", en: "One-time code" },
    "admin.2fa.confirm" => { bg: "Потвърди", en: "Confirm" },
    "admin.2fa.disable" => { bg: "Изключи 2FA", en: "Disable 2FA" },
    "admin.2fa.enabled" => { bg: "2FA е включена.", en: "2FA enabled." },
    "admin.2fa.disabled" => { bg: "2FA е изключена.", en: "2FA disabled." },
    "err.2fa_invalid" => { bg: "Невалиден еднократен код.", en: "Invalid one-time code." },
    "err.2fa_required" => { bg: "Изисква се еднократен код.", en: "One-time code required." },
    "err.2fa_no_setup" => { bg: "Няма започнато настройване на 2FA.", en: "No 2FA setup started." },
    "auth.totp" => { bg: "Еднократен код", en: "One-time code" },
    "admin.backup.done" => { bg: "Качено", en: "Uploaded" },
    "admin.backup.scripts" => {
        bg: "Локално: ./scripts/backup.sh (SurrealQL дъмп в backups/) и ./scripts/restore.sh <файл>.",
        en: "Local: ./scripts/backup.sh (SurrealQL dump to backups/) and ./scripts/restore.sh <file>."
    },
    "err.backup_info" => { bg: "Не може да се прочетат таблиците.", en: "Cannot read the tables." },
    "err.backup_empty" => { bg: "Дъмпът е празен.", en: "The dump is empty." },
    "err.backup_too_large" => { bg: "Дъмпът е твърде голям.", en: "The dump is too large." },
    "nap.title" => {
        bg: "НАП одиторски файл (Наредба Н-18)",
        en: "NAP audit file (Ordinance N-18)"
    },
    "nap.hint" => {
        bg: "Стандартизираният одиторски файл за поръчки с доставки през месеца се подава към НАП от 1-во до 15-то число на следващия месец.",
        en: "The standardized audit file for orders delivered in the month is submitted to the NAP from the 1st to the 15th of the following month."
    },
    "nap.year" => { bg: "Година", en: "Year" },
    "nap.month" => { bg: "Месец", en: "Month" },
    "nap.generate" => { bg: "Генерирай", en: "Generate" },
    "nap.download" => { bg: "Изтегли XML", en: "Download XML" },
    "nap.orders_found" => { bg: "Включени поръчки", en: "Orders included" },

    // Известия
    "notifications.title" => { bg: "Известия", en: "Notifications" },
    "notifications.hint" => {
        bg: "Изберете как да получавате известия при събития по поръчките. По подразбиране всички канали са включени.",
        en: "Choose how to receive order event notifications. All channels are enabled by default."
    },
    "notifications.event" => { bg: "Събитие", en: "Event" },
    "notifications.email" => { bg: "Имейл", en: "Email" },
    "notifications.log" => { bg: "Лог", en: "Log" },
    "notifications.saved" => { bg: "Предпочитанията са запазени.", en: "Preferences saved." },
    "notifications.event_created" => { bg: "Поръчката е приета", en: "Order placed" },
    "notifications.event_paid" => { bg: "Поръчката е платена", en: "Order paid" },
    "notifications.event_cancelled" => { bg: "Поръчката е анулирана", en: "Order cancelled" },
    "notifications.event_shipped" => { bg: "Поръчката е изпратена", en: "Order shipped" },
    "notifications.sms" => { bg: "SMS", en: "SMS" },
    "notifications.event_cart_reminder" => { bg: "Напомняне за количка", en: "Cart reminder" },
    "notifications.event_newsletter" => { bg: "Новини от магазина", en: "Newsletter" },
    "notifications.event_birthday" => { bg: "Рожден ден", en: "Birthday" },
    // Web push (браузърни известия)
    "push.title" => { bg: "Браузърни известия", en: "Browser notifications" },
    "push.off" => { bg: "Известия изключени", en: "Notifications off" },
    "push.on" => { bg: "Известия включени", en: "Notifications on" },
    "push.turn_on" => { bg: "Включи известията", en: "Turn on notifications" },
    "push.turn_off" => { bg: "Изключи известията", en: "Turn off notifications" },
    "push.denied" => { bg: "Известията са забранени в браузъра", en: "Notifications are blocked in the browser" },
    "push.unsupported" => { bg: "Браузърът не поддържа известия", en: "This browser does not support notifications" },
    "push.no_sw" => { bg: "Service worker-ът е недостъпен — известията не могат да се включат.", en: "The service worker is unavailable — notifications cannot be enabled." },
    "push.denied_err" => { bg: "Браузърът отказа разрешение за известия.", en: "The browser refused notification permission." },
    "push.subscribe_failed" => { bg: "Абонаментът за известия не бе успешен.", en: "The push subscription failed." },
    "push.unsubscribe_failed" => { bg: "Абонаментът не бе премахнат.", en: "The subscription could not be removed." },
    "push.invalid_subscription" => { bg: "Некоректни данни за абонамент.", en: "Invalid subscription data." },
    "push.send_failed" => { bg: "Известието не бе изпратено.", en: "The notification could not be sent." },
    "push.vapid_missing" => { bg: "Липсват VAPID ключове за известия.", en: "VAPID keys are missing." },
    "push.admin_title" => { bg: "Web push известия", en: "Web push notifications" },
    "push.admin_hint" => {
        bg: "Абонаментите се събират от бутона в хедъра. Тестът изпраща до твоите устройства, а „на всички“ — до всички абонаменти.",
        en: "Subscriptions come from the bell button in the header. A test goes to your devices, “send to all” goes to every subscription."
    },
    "push.test_title" => { bg: "Тестово известие", en: "Test notification" },
    "push.test_body" => { bg: "Ако виждате това, браузърните известия работят.", en: "If you see this, browser notifications are working." },
    "push.send_test" => { bg: "Изпрати тест на мен", en: "Send a test to me" },
    "push.send_all" => { bg: "Изпрати на всички", en: "Send to everyone" },
    "push.sent" => { bg: "Изпратени: {ok}, неуспешни: {failed}", en: "Sent: {ok}, failed: {failed}" },
    "push.no_subs" => { bg: "Няма активни абонаменти.", en: "No active subscriptions." },

    // Marketplace — продавачи (Фаза 3)
    "admin.nav.sellers" => { bg: "Продавачи", en: "Sellers" },
    "admin.sellers.title" => { bg: "Продавачи (marketplace)", en: "Sellers (marketplace)" },
    "admin.sellers.hint" => {
        bg: "Продуктите на продавач се отчитат към него при поръчка; платформата удържа комисиона, а изплащането се отбелязва тук.",
        en: "A seller's products are attributed to them on order; the platform keeps a commission and payouts are recorded here."
    },
    "admin.sellers.list" => { bg: "Списък с продавачи", en: "Sellers" },
    "admin.sellers.new" => { bg: "Нов продавач", en: "New seller" },
    "admin.sellers.edit" => { bg: "Редакция на продавач", en: "Edit seller" },
    "admin.sellers.name" => { bg: "Име", en: "Name" },
    "admin.sellers.slug" => { bg: "Slug (латиница, тирета)", en: "Slug (latin, hyphens)" },
    "admin.sellers.email" => { bg: "Имейл за връзка", en: "Contact email" },
    "admin.sellers.user_email" => { bg: "Потребителски акаунт (имейл)", en: "User account (email)" },
    "admin.sellers.user_email_hint" => {
        bg: "По желание: имейл на регистриран потребител, който получава достъп до /seller. Празно — без портал.",
        en: "Optional: email of a registered user who gets access to /seller. Empty — no portal."
    },
    "admin.sellers.commission" => { bg: "Комисиона %", en: "Commission %" },
    "admin.sellers.active" => { bg: "Активен", en: "Active" },
    "admin.sellers.inactive" => { bg: "неактивен", en: "inactive" },
    "admin.sellers.contact" => { bg: "Контакт", en: "Contact" },
    "admin.sellers.account" => { bg: "акаунт", en: "account" },
    "admin.sellers.no_user" => { bg: "няма свързан акаунт", en: "no linked account" },
    "admin.sellers.gross" => { bg: "Оборот", en: "Gross" },
    "admin.sellers.net" => { bg: "Нетно", en: "Net" },
    "admin.sellers.pending" => { bg: "За изплащане", en: "To pay out" },
    "admin.sellers.paid" => { bg: "Изплатено", en: "Paid out" },
    "admin.sellers.pay" => { bg: "Изплати", en: "Mark paid" },
    "admin.sellers.pay_confirm_title" => { bg: "Изплащане на продавач", en: "Seller payout" },
    "admin.sellers.pay_confirm_text" => {
        bg: "Да се отбележат ли всички неизплатени продажби на {name} като изплатени?",
        en: "Mark all unpaid sales of {name} as paid out?"
    },
    "admin.sellers.delete_confirm_title" => { bg: "Изтриване на продавач", en: "Delete seller" },
    "admin.sellers.delete_confirm_text" => {
        bg: "Да се изтрие ли {name}? Продуктите му се откачват; историята на поръчките остава.",
        en: "Delete {name}? Their products are detached; order history remains."
    },
    "admin.sellers.saved" => { bg: "Продавачът е запазен.", en: "Seller saved." },
    "admin.sellers.deleted" => { bg: "Продавачът е изтрит.", en: "Seller deleted." },
    "admin.sellers.paid_done" => { bg: "Отбелязани като изплатени: {n} реда.", en: "Marked as paid: {n} lines." },
    "admin.sellers.empty" => { bg: "Още няма продавачи.", en: "No sellers yet." },
    "admin.products.seller" => { bg: "Продавач", en: "Seller" },
    "catalog.seller" => { bg: "Продавач", en: "Seller" },
    "admin.products.seller_none" => { bg: "Без продавач (магазинът)", en: "No seller (store)" },
    "seller.title" => { bg: "Панел на продавача", en: "Seller portal" },
    "seller.login" => { bg: "Вход", en: "Sign in" },
    "seller.commission" => { bg: "Комисиона", en: "Commission" },
    "seller.slug" => { bg: "Slug", en: "Slug" },
    "seller.gross" => { bg: "Оборот", en: "Gross" },
    "seller.commission_amount" => { bg: "Комисиона на платформата", en: "Platform commission" },
    "seller.net" => { bg: "Нетни приходи", en: "Net earnings" },
    "seller.pending" => { bg: "За изплащане", en: "Pending payout" },
    "seller.paid" => { bg: "Изплатено", en: "Paid out" },
    "seller.sales_title" => { bg: "Продажби", en: "Sales" },
    "seller.no_sales" => { bg: "Още няма продажби.", en: "No sales yet." },
    "seller.col_order" => { bg: "Поръчка", en: "Order" },
    "seller.col_date" => { bg: "Дата", en: "Date" },
    "seller.col_product" => { bg: "Продукт", en: "Product" },
    "seller.col_qty" => { bg: "Кол.", en: "Qty" },
    "seller.col_unit" => { bg: "Ед. цена", en: "Unit price" },
    "seller.col_gross" => { bg: "Бруто", en: "Gross" },
    "seller.col_net" => { bg: "Нетно", en: "Net" },
    "seller.col_payout" => { bg: "Изплащане", en: "Payout" },
    "seller.payout_paid" => { bg: "изплатено", en: "paid" },
    "seller.payout_pending" => { bg: "чака", en: "pending" },
    "seller.products_title" => { bg: "Моите продукти", en: "My products" },
    "seller.no_products" => { bg: "Няма продукти, възложени на този продавач.", en: "No products assigned to this seller." },
    "seller.col_code" => { bg: "Код", en: "Code" },
    "seller.col_name" => { bg: "Име", en: "Name" },
    "seller.col_price" => { bg: "Цена", en: "Price" },
    "seller.col_stock" => { bg: "Наличност", en: "Stock" },
    "seller.col_active" => { bg: "Активен", en: "Active" },
    "err.seller_slug_invalid" => {
        bg: "Slug-ът може да съдържа само латински букви, цифри, тире и долно черта.",
        en: "Slug may contain only latin letters, digits, hyphen and underscore."
    },
    "err.seller_slug_taken" => { bg: "Вече има продавач с този slug.", en: "A seller with this slug already exists." },
    "err.not_seller" => {
        bg: "Профилът ви не е свързан с продавач.",
        en: "Your account is not linked to a seller."
    },
    // Настройки: табове SMTP/парола и S3 архивиране
    "admin.settings.tab_general" => { bg: "Общи", en: "General" },
    "admin.settings.tab_smtp" => { bg: "SMTP и възстановяване на парола", en: "SMTP & password recovery" },
    "admin.settings.tab_s3" => { bg: "S3 архивиране", en: "S3 backup" },
    "admin.pwreset.title" => { bg: "Възстановяване на парола", en: "Password recovery" },
    "admin.pwreset.hint" => {
        bg: "Клиентите могат да поискат линк за нова парола от страницата за вход („Забравена парола?“). Писмото тръгва през SMTP настройките по-горе; линкът е валиден 1 час и след смяна всички сесии се прекратяват.",
        en: "Customers can request a new-password link from the sign-in page (“Forgot password?”). The email goes through the SMTP settings above; the link is valid for 1 hour and all sessions are revoked after the change."
    },
    "admin.pwreset.enabled" => { bg: "Разреши „Забравена парола“", en: "Enable “Forgot password”" },
    "admin.s3.title" => { bg: "S3 архивиране на базата", en: "Database S3 backup" },
    "admin.s3.hint" => {
        bg: "S3-съвместимо хранилище (AWS S3, MinIO, Cloudflare R2) за JSON дъмп на базата. За Cloudflare R2 регионът е auto.",
        en: "S3-compatible storage (AWS S3, MinIO, Cloudflare R2) for the JSON database dump. For Cloudflare R2 the region is auto."
    },
    "admin.s3.endpoint" => { bg: "Endpoint", en: "Endpoint" },
    "admin.s3.region" => { bg: "Регион", en: "Region" },
    "admin.s3.bucket" => { bg: "Bucket", en: "Bucket" },
    "admin.s3.access_key" => { bg: "Access key ID", en: "Access key ID" },
    "admin.s3.secret_key" => { bg: "Secret access key", en: "Secret access key" },
    "admin.s3.prefix" => { bg: "Папка (prefix)", en: "Folder (prefix)" },
    "admin.s3.run" => { bg: "Направи backup сега", en: "Back up now" },
    "admin.s3.done" => { bg: "Backup качен", en: "Backup uploaded" },
    "auth.forgot" => { bg: "Забравена парола?", en: "Forgot password?" },
    "forgot.title" => { bg: "Възстановяване на парола", en: "Password recovery" },
    "forgot.hint" => {
        bg: "Въведете имейла на акаунта си — ще получите връзка за нова парола.",
        en: "Enter your account email — we will send you a link to set a new password."
    },
    "forgot.action" => { bg: "Изпрати връзка", en: "Send the link" },
    "forgot.sent" => {
        bg: "Ако има акаунт с този имейл, изпратихме писмо с връзка за нова парола.",
        en: "If an account with this email exists, we have sent a link to set a new password."
    },
    "forgot.back" => { bg: "Към вход", en: "Back to sign in" },
    "reset.title" => { bg: "Нова парола", en: "New password" },
    "reset.hint" => { bg: "Въведете новата си парола (поне 6 знака).", en: "Enter your new password (at least 6 characters)." },
    "reset.action" => { bg: "Смени паролата", en: "Change password" },
    "reset.done" => {
        bg: "Паролата е сменена. Можете да влезете с новата парола.",
        en: "Password changed. You can now sign in with the new password."
    },
    "err.password_reset_disabled" => { bg: "Възстановяването на парола е изключено.", en: "Password recovery is disabled." },
    "err.reset_token_invalid" => {
        bg: "Връзката е невалидна или изтекла. Поискайте нова.",
        en: "The link is invalid or expired. Please request a new one."
    },
    "err.s3_not_configured" => {
        bg: "S3 архивирането не е конфигурирано (endpoint, bucket, ключове).",
        en: "S3 backup is not configured (endpoint, bucket, keys)."
    },
    "err.s3_upload_failed" => { bg: "Качването в S3 се провали.", en: "S3 upload failed." },
    "err.s3_endpoint_invalid" => {
        bg: "Endpoint трябва да започва с http:// или https://.",
        en: "Endpoint must start with http:// or https://."
    },
    "err.smtp_not_configured" => {
        bg: "SMTP не е конфигуриран — писмата се записват само в лога.",
        en: "SMTP is not configured — messages are logged only."
    },
    "err.smtp_from_invalid" => {
        bg: "Невалиден адрес на подателя (EMAIL_FROM).",
        en: "Invalid sender address (EMAIL_FROM)."
    },
    "err.email_invalid" => { bg: "Невалиден имейл адрес.", en: "Invalid email address." },
    "admin.settings.title" => { bg: "Настройки на магазина", en: "Shop settings" },
    "admin.settings.hint" => {
        bg: "Данните на продавача се ползват във фактурите и НАП файловете.",
        en: "The seller details are used on invoices and NAP files."
    },
    "admin.settings.name" => { bg: "Име на фирмата (продавач)", en: "Company name (seller)" },
    "admin.settings.address" => { bg: "Адрес на фирмата", en: "Company address" },
    "admin.settings.eshop_n" => { bg: "Уникален № на е-магазина (НАП)", en: "E-shop number (NAP)" },
    "admin.settings.domain" => { bg: "Домейн на магазина", en: "E-shop domain" },
    "admin.settings.eshop_type" => { bg: "Вид на магазина", en: "E-shop type" },
    "admin.settings.own_domain" => { bg: "Собствен домейн", en: "Own domain" },
    "admin.settings.platform" => { bg: "Онлайн платформа", en: "Online platform" },
    "admin.settings.saved" => { bg: "Настройките са запазени.", en: "Settings saved." },
    "admin.settings.r2_title" => { bg: "Cloudflare R2 — снимки", en: "Cloudflare R2 — images" },
    "admin.settings.r2_hint" => {
        bg: "Стойностите се пазят в базата и се използват от сървъра при качване на продуктови изображения. Оставете всички полета празни, за да изключите качването.",
        en: "Values are stored in the database and used by the server when uploading product images. Leave all fields empty to disable uploads."
    },
    "admin.settings.r2_account" => { bg: "Account ID", en: "Account ID" },
    "admin.settings.r2_access" => { bg: "Access Key ID", en: "Access Key ID" },
    "admin.settings.r2_secret" => { bg: "Secret Access Key", en: "Secret Access Key" },
    "admin.settings.r2_bucket" => { bg: "Bucket", en: "Bucket" },
    "admin.settings.r2_public" => {
        bg: "Публичен адрес на bucket-а (Public Base URL)",
        en: "Public bucket URL (Public Base URL)"
    },
    "admin.settings.r2_endpoint" => {
        bg: "Endpoint (по избор — за MinIO)",
        en: "Endpoint (optional — for MinIO)"
    },
    "admin.settings.smtp_title" => { bg: "Транзакционна поща (SMTP)", en: "Transactional email (SMTP)" },
    "admin.settings.smtp_hint" => {
        bg: "Използва се за известия за поръчки. Хостът по подразбиране е Alibaba Direct Mail (Германия). Без потребител и парола известията се записват само в лога.",
        en: "Used for order notifications. The default host is Alibaba Direct Mail (Germany). Without user and password notifications are only logged."
    },
    "admin.settings.smtp_host" => { bg: "SMTP хост", en: "SMTP host" },
    "admin.settings.smtp_port" => { bg: "SMTP порт", en: "SMTP port" },
    "admin.settings.smtp_user" => { bg: "Потребител", en: "User" },
    "admin.settings.smtp_password" => { bg: "Парола", en: "Password" },
    "admin.settings.smtp_from" => { bg: "От (имейл)", en: "From (email)" },
    "admin.settings.smtp_test_to" => { bg: "Тест до имейл", en: "Test to email" },
    "admin.settings.smtp_test" => { bg: "Изпрати тест", en: "Send test" },
    "admin.settings.smtp_test_sent" => {
        bg: "Тестовото писмо е изпратено.",
        en: "Test email sent."
    },

    // Плъгини за куриери
    "admin.plugins.title" => { bg: "Куриерски плъгини", en: "Courier plugins" },
    "admin.plugins.hint" => {
        bg: "Плъгините се активират по желание; настройките се пазят в базата. Еконт използва XML API, Speedy — JSON API (товарителница, статус, отказ).",
        en: "Plugins are activated on demand; settings are stored in the database. Econt uses the XML API, Speedy the JSON API (waybill, status, cancel)."
    },
    "admin.plugins.enable" => { bg: "Активиран", en: "Enabled" },
    "admin.plugins.username" => { bg: "Потребител в e-Econt", en: "e-Econt username" },
    "admin.plugins.password" => { bg: "Парола", en: "Password" },
    "admin.plugins.test_mode" => { bg: "Тестова система (demo.econt.com)", en: "Test system (demo.econt.com)" },
    "admin.plugins.sender_name" => { bg: "Име на подателя", en: "Sender name" },
    "admin.plugins.sender_city" => { bg: "Град на подателя", en: "Sender city" },
    "admin.plugins.sender_post_code" => { bg: "Пощенски код на подателя", en: "Sender post code" },
    "admin.plugins.sender_address" => { bg: "Адрес на подателя", en: "Sender address" },
    "admin.plugins.sender_phone" => { bg: "Телефон на подателя", en: "Sender phone" },
    "admin.plugins.sender_email" => { bg: "Имейл на подателя", en: "Sender email" },
    "admin.plugins.sender_office_code" => { bg: "Офис на подателя (по избор)", en: "Sender office (optional)" },
    "admin.plugins.payment_key_word" => {
        bg: "Клиентски номер на платец (key word, за плащане по договор)",
        en: "Payer client number (key word, for credit payment)"
    },
    "admin.plugins.payment_hint" => {
        bg: "При плащане по договор името на подателя трябва да съвпада с името на акаунта в e-Econt.",
        en: "For credit payment the sender name must match the e-Econt account name."
    },
    "admin.plugins.default_weight" => { bg: "Тегло по подразбиране (кг)", en: "Default weight (kg)" },
    "admin.plugins.test" => { bg: "Тест", en: "Test" },
    "admin.plugins.test_ok" => {
        bg: "Връзката е наред:",
        en: "Connection is OK:"
    },
    "admin.plugins.service_id" => { bg: "Услуга (serviceId)", en: "Service (serviceId)" },
    "admin.plugins.sender_office_id" => {
        bg: "Офис за отдалечане (dropoffOfficeId, по избор)",
        en: "Drop-off office (dropoffOfficeId, optional)"
    },
    "admin.plugins.create_econt" => { bg: "Еконт: товарителница", en: "Econt: waybill" },
    "admin.plugins.create_speedy" => { bg: "Speedy: товарителница", en: "Speedy: waybill" },
    "admin.plugins.create_boxnow" => { bg: "BoxNow: товарителница", en: "BoxNow: waybill" },
    "admin.plugins.client_id" => { bg: "Client ID", en: "Client ID" },
    "admin.plugins.client_secret" => { bg: "Client Secret", en: "Client Secret" },
    "admin.plugins.origin_location_id" => {
        bg: "Точка за вземане (locationId от /origins)",
        en: "Pick-up point (locationId from /origins)"
    },
    "admin.plugins.destination_location_id" => {
        bg: "Шкаф за доставка (locationId от /destinations)",
        en: "Destination locker (locationId from /destinations)"
    },
    "admin.plugins.boxnow_locker_hint" => {
        bg: "Статусът на пратката се публикува по webhook от BoxNow. Шкафът за доставка се задава тук по подразбиране; избор на шкаф от клиента при плащане е следваща стъпка.",
        en: "Parcel status is published by the BoxNow webhook. The destination locker is set here by default; letting the customer pick a locker at checkout is the next step."
    },
    "admin.payments.title" => { bg: "Плащане", en: "Payments" },
    "admin.payments.hint" => {
        bg: "Начините на плащане са плъгини: включете поне един, за да може клиентите да плащат. Ключовете на Stripe се задават в средата (STRIPE_SECRET_KEY, STRIPE_WEBHOOK_SECRET).",
        en: "Payment methods are plugins: enable at least one so customers can pay. Stripe keys come from the environment (STRIPE_SECRET_KEY, STRIPE_WEBHOOK_SECRET)."
    },
    "admin.payments.stripe_enabled" => { bg: "Stripe (карта, Checkout)", en: "Stripe (card, Checkout)" },
    "admin.payments.stripe_hint" => {
        bg: "Webhook адрес: /webhook/stripe — подписът се проверява с STRIPE_WEBHOOK_SECRET.",
        en: "Webhook endpoint: /webhook/stripe — the signature is verified with STRIPE_WEBHOOK_SECRET."
    },
    "admin.payments.paysera_title" => { bg: "Paysera (карта и банкови връзки)", en: "Paysera (cards and bank links)" },
    "admin.payments.airwallex_title" => { bg: "Airwallex", en: "Airwallex" },
    "admin.payments.project_id" => { bg: "Project ID", en: "Project ID" },
    "admin.payments.project_password" => { bg: "Project password", en: "Project password" },
    "admin.ai.title" => { bg: "AI — SEO и преводи", en: "AI — SEO and translations" },
    "admin.ai.hint" => {
        bg: "Клучовете се пазят в базата. Mistral AI или LongCat AI (OpenAI-съвместим API) генерират SEO заглавие, описание и ключови думи и превеждат продуктите.",
        en: "Keys are stored in the database. Mistral AI or LongCat AI (OpenAI-compatible API) generate SEO title, description and keywords and translate products."
    },
    "admin.ai.provider" => { bg: "Доставчик", en: "Provider" },
    "admin.ai.api_key" => { bg: "API ключ", en: "API key" },
    "admin.ai.model" => { bg: "Модел (по избор)", en: "Model (optional)" },
    "admin.products.ai_translate" => { bg: "Превод (AI)", en: "Translation (AI)" },
    "admin.products.ai_to_en" => { bg: "Преведи на английски", en: "Translate to English" },
    "admin.products.ai_to_bg" => { bg: "Преведи на български", en: "Translate to Bulgarian" },
    "admin.products.ai_seo" => { bg: "SEO (AI)", en: "SEO (AI)" },
    "admin.products.ai_seo_bg" => { bg: "SEO на български", en: "SEO in Bulgarian" },
    "admin.products.ai_seo_en" => { bg: "SEO на английски", en: "SEO in English" },
    "admin.products.ai_need_save" => {
        bg: "Запазете продукта първо, после използвайте AI.",
        en: "Save the product first, then use AI."
    },
    "admin.products.ai_done" => { bg: "Готово.", en: "Done." },
    "admin.products.name_bg" => { bg: "Име (български)", en: "Name (Bulgarian)" },
    "admin.products.name_en" => { bg: "Име (английски)", en: "Name (English)" },
    "admin.products.seo_title_bg" => { bg: "SEO заглавие (BG)", en: "SEO title (BG)" },
    "admin.products.seo_title_en" => { bg: "SEO заглавие (EN)", en: "SEO title (EN)" },
    "admin.products.seo_desc_bg" => { bg: "SEO описание (BG)", en: "SEO description (BG)" },
    "admin.products.seo_desc_en" => { bg: "SEO описание (EN)", en: "SEO description (EN)" },
    "admin.products.seo_keywords_bg" => { bg: "Ключови думи (BG)", en: "Keywords (BG)" },
    "admin.products.seo_keywords_en" => { bg: "Ключови думи (EN)", en: "Keywords (EN)" },
    "admin.products.ai_extract" => { bg: "Извличане от етикет/спецификация (AI)", en: "Extract from label/spec (AI)" },
    "admin.products.ai_extract_hint" => {
        bg: "Качете снимка или PDF на етикета — AI извлича съставки, тегло, мощност и др. според типа документ.",
        en: "Upload a photo or PDF of the label — AI extracts ingredients, weight, power etc. based on the document type."
    },
    "admin.products.ai_to_description" => { bg: "Добави към описание", en: "Add to description" },
    "admin.products.kind_food" => { bg: "Хранителен продукт", en: "Food" },
    "admin.products.kind_supplement" => { bg: "Хранителна добавка", en: "Supplement" },
    "admin.products.kind_pet" => { bg: "Котешка/кучешка храна", en: "Pet food" },
    "admin.products.kind_machine" => { bg: "Машина/инструмент", en: "Machine/tool" },
    "admin.products.kind_other" => { bg: "Друг", en: "Other" },
    "admin.payments.public_base_url" => {
        bg: "Публичен адрес (VPS/IP) за callback и връщане",
        en: "Public address (VPS/IP) for callback and return"
    },
    "admin.payments.api_key" => { bg: "API key", en: "API key" },
    "admin.payments.client_id" => { bg: "Client ID", en: "Client ID" },
    "admin.plugins.oss_hint" => {
        bg: "Активира продажби извън България: данъчният номер на фирма от ЕС се проверява в VIES и фактурата е с нулево ДДС (обратно начисляне). За България VIES подпълва името на фирмата.",
        en: "Enables sales outside Bulgaria: an EU company VAT number is validated in VIES and the invoice is zero-rated (reverse charge). For Bulgaria VIES fills in the company name."
    },
    "admin.plugins.create" => { bg: "Създай товарителница", en: "Create waybill" },
    "admin.plugins.track" => { bg: "Статус", en: "Status" },
    "admin.plugins.cancel" => { bg: "Отказ", en: "Cancel" },
    "admin.plugins.cancel_ok" => {
        bg: "Заявката за пратка е отказана.",
        en: "The shipment request was cancelled."
    },
    "admin.orders.shipping" => { bg: "Доставка", en: "Shipping" },
    "oss.report_title" => { bg: "OSS справка по държави", en: "OSS report by country" },
    "oss.report_hint" => {
        bg: "Нулевите ДДС продажби по държави за избраната година — за ръчната OSS справка-декларация в НАП.",
        en: "Zero-rated sales by country for the selected year — for the manual OSS declaration in the NRA."
    },
    "oss.report_show" => { bg: "Покажи", en: "Show" },
    "oss.report_empty" => {
        bg: "Няма продажби извън България за избраната година.",
        en: "No sales outside Bulgaria for the selected year."
    },
    "oss.country" => { bg: "Държава", en: "Country" },
    "oss.orders" => { bg: "Фактури", en: "Invoices" },
    "oss.net" => { bg: "Нето", en: "Net" },
    "oss.vat" => { bg: "ДДС", en: "VAT" },
    "oss.gross" => { bg: "Бруто", en: "Gross" },

    // Рецензии
    "reviews.title" => { bg: "Рецензии", en: "Reviews" },
    "reviews.empty" => { bg: "Все още няма рецензии.", en: "No reviews yet." },
    "reviews.write_title" => { bg: "Напишете рецензия", en: "Write a review" },
    "reviews.edit_title" => { bg: "Редакция на рецензия", en: "Edit review" },
    "reviews.rating" => { bg: "Оценка", en: "Rating" },
    "reviews.comment" => { bg: "Коментар", en: "Comment" },
    "reviews.comment_ph" => {
        bg: "Споделете вашето преживяване…",
        en: "Share your experience…"
    },
    "reviews.submit" => { bg: "Изпрати", en: "Submit" },
    "err.review_rating" => { bg: "Оценката трябва да е между 1 и 5.", en: "Rating must be between 1 and 5." },

    // Плащане
    "payment.provider" => { bg: "Начин на плащане", en: "Payment method" },
    "payment.no_providers" => {
        bg: "Няма активиран начин на плащане — включете поне един в Настройки → Плащане.",
        en: "No payment method is enabled — enable at least one under Settings → Payments."
    },
    "payment.title" => { bg: "Плащане", en: "Payment" },
    "payment.pay_card" => { bg: "Плати с карта", en: "Pay by card" },
    "payment.starting" => { bg: "Създаване на сесия…", en: "Starting…" },
    "payment.hint" => {
        bg: "Ще бъдете пренасочени към защитена страница на Stripe.",
        en: "You will be redirected to Stripe's secure page."
    },
    "payment.paid_ok" => { bg: "Плащането е получено. Благодарим ви!", en: "Payment received. Thank you!" },
    "payment.closed_note" => {
        bg: "Тази поръчка вече не чака плащане.",
        en: "This order is no longer waiting for payment."
    },
    "err.already_paid" => { bg: "Поръчката вече е платена.", en: "This order is already paid." },
    "err.stripe_not_configured" => {
        bg: "Плащането онлайн не е конфигурирано (липсва STRIPE_SECRET_KEY).",
        en: "Online payment is not configured (STRIPE_SECRET_KEY missing)."
    },
    "err.stripe_request" => {
        bg: "Грешка при плащането — опитайте отново по-късно.",
        en: "Payment error — please try again later."
    },

    // Профил / адреси / желания
    "profile.title" => { bg: "Моят профил", en: "My profile" },
    "profile.birthday_title" => { bg: "Рожден ден", en: "Birthday" },
    "profile.birthday_hint" => {
        bg: "Ще ви поздравим на този ден. Можете да го пропуснете.",
        en: "We will greet you on that day. You can leave it empty."
    },
    "profile.birthday" => { bg: "Рожден ден", en: "Birthday" },
    "profile.password_title" => { bg: "Смяна на паролата", en: "Change password" },
    "profile.current_password" => { bg: "Текуща парола", en: "Current password" },
    "profile.new_password" => { bg: "Нова парола", en: "New password" },
    "profile.change_password" => { bg: "Смени паролата", en: "Change password" },
    "profile.password_ok" => { bg: "Паролата е сменена.", en: "Password changed." },
    "profile.must_change" => {
        bg: "Задължителна смяна на паролата — за да продължите, въведете текущата и нова парола.",
        en: "You must change your password before continuing — enter the current and a new password."
    },
    "address.title" => { bg: "Адреси за доставка", en: "Delivery addresses" },
    "address.default_badge" => { bg: "По подразбиране", en: "Default" },
    "address.add" => { bg: "Нов адрес", en: "Add address" },
    "address.set_default" => { bg: "По подразбиране", en: "Set default" },
    "address.delete_title" => { bg: "Изтриване на адрес", en: "Delete address" },
    "address.delete_text" => {
        bg: "Сигурни ли сте, че искате да изтриете този адрес?",
        en: "Are you sure you want to delete this address?"
    },
    "err.address_required" => {
        bg: "Моля, попълнете име, улица и град.",
        en: "Please fill in name, street and city."
    },
    "wishlist.title" => { bg: "Желани продукти", en: "Wishlist" },
    "wishlist.empty" => { bg: "Все още няма желани продукти.", en: "No wishlist items yet." },
    "wishlist.remove" => { bg: "Премахни", en: "Remove" },
    "wishlist.toggle" => { bg: "В желаните", en: "In wishlist" },

    // Мои поръчки (списък)
    "orders.list_title" => { bg: "Моите поръчки", en: "My orders" },
    "orders.filter_all" => { bg: "Всички статуси", en: "All statuses" },
    "orders.cancel" => { bg: "Анулирай", en: "Cancel" },
    "orders.cancel_title" => { bg: "Анулация на поръчка", en: "Cancel order" },
    "orders.cancel_text" => {
        bg: "Анулирането освобождава резервираната наличност. Потвърждавате ли?",
        en: "Cancelling releases the reserved stock. Are you sure?"
    },
    "orders.empty" => { bg: "Все още нямате поръчки.", en: "No orders yet." },
    "err.order_cannot_cancel" => {
        bg: "Тази поръчка не може да бъде анулирана.",
        en: "This order cannot be cancelled."
    },
    "rma.title" => { bg: "Връщания и рекламации", en: "Returns & refunds" },
    "rma.request" => { bg: "Заявка за връщане", en: "Request a return" },
    "rma.request_title" => { bg: "Заявка за връщане на продукти", en: "Return request" },
    "rma.hint" => {
        bg: "Изберете количествата, които желаете да върнете, и посочете причина.",
        en: "Choose the quantities you want to return and give a reason."
    },
    "rma.reason" => { bg: "Причина за връщане", en: "Reason for return" },
    "rma.submit" => { bg: "Изпрати заявка", en: "Submit request" },
    "rma.status" => { bg: "Статус", en: "Status" },
    "rma.items" => { bg: "Продукти", en: "Items" },
    "rma.refund" => { bg: "Възстановена сума", en: "Refunded amount" },
    "rma.date" => { bg: "Дата", en: "Date" },
    "rma.return_qty" => { bg: "Количество за връщане", en: "Quantity to return" },
    "rma.status.requested" => { bg: "Заявена", en: "Requested" },
    "rma.status.approved" => { bg: "Одобрена", en: "Approved" },
    "rma.status.rejected" => { bg: "Отказана", en: "Rejected" },
    "rma.status.received" => { bg: "Получена", en: "Received" },
    "rma.status.refunded" => { bg: "Сумата е възстановена", en: "Refunded" },
    "admin.nav.rmas" => { bg: "Връщания", en: "Returns" },
    "admin.rmas.title" => { bg: "Връщания (RMA)", en: "Returns (RMA)" },
    "admin.rmas.empty" => { bg: "Няма заявки за връщане.", en: "No return requests." },
    "admin.rmas.order" => { bg: "Поръчка", en: "Order" },
    "admin.rmas.customer" => { bg: "Клиент", en: "Customer" },
    "admin.rmas.reason" => { bg: "Причина", en: "Reason" },
    "admin.rmas.actions" => { bg: "Действия", en: "Actions" },
    "admin.rmas.approve" => { bg: "Одобри", en: "Approve" },
    "admin.rmas.reject" => { bg: "Откажи", en: "Reject" },
    "admin.rmas.mark_received" => { bg: "Отбележи получена", en: "Mark received" },
    "admin.rmas.refund" => { bg: "Възстанови сума", en: "Refund" },
    "admin.rmas.filter_all" => { bg: "Всички", en: "All" },
    "err.rma_reason_required" => { bg: "Моля, посочете причина.", en: "Please provide a reason." },
    "err.rma_items_invalid" => {
        bg: "Изберете поне един продукт за връщане.",
        en: "Select at least one item to return."
    },
    "err.rma_order_not_refundable" => {
        bg: "За тази поръчка не може да се заяви връщане.",
        en: "This order is not eligible for return."
    },
    "err.rma_item_not_in_order" => {
        bg: "Продуктът не е част от поръчката.",
        en: "Item is not part of the order."
    },
    "err.rma_qty_exceeded" => {
        bg: "Количеството надвишава поръчаното.",
        en: "Quantity exceeds the ordered amount."
    },
    "err.rma_not_found" => { bg: "Заявката не е намерена.", en: "Return request not found." },
    "err.rma_status_invalid" => { bg: "Невалиден статус.", en: "Invalid status." },
    "err.rma_not_approved" => {
        bg: "Заявката не е одобрена.",
        en: "Request is not approved."
    },
    "err.rma_already_refunded" => {
        bg: "Сумата вече е възстановена.",
        en: "Amount already refunded."
    },
    "err.refund_failed" => {
        bg: "Възстановяването на сумата не успя.",
        en: "The refund failed."
    },
    "pdf.invoice" => { bg: "Фактура (PDF)", en: "Invoice (PDF)" },
    "pdf.packing" => { bg: "Товарителница (PDF)", en: "Packing slip (PDF)" },
    "pdf.label" => { bg: "Етикет (PDF)", en: "Label (PDF)" },
    "pdf.print_docs" => { bg: "Документи", en: "Documents" },
    "pdf.print_labels" => { bg: "Печат на етикети (PDF)", en: "Print labels (PDF)" },
    "pdf.downloading" => { bg: "Генериране на PDF…", en: "Generating PDF…" },
    "err.order_not_paid" => { bg: "Поръчката още не е платена.", en: "Order is not paid yet." },
    "err.invoice_failed" => { bg: "Фактурата не можа да бъде издадена.", en: "Invoice could not be issued." },
    "err.pdf_kind_invalid" => { bg: "Невалиден тип документ.", en: "Invalid document type." },
    "err.pdf_labels_invalid" => { bg: "Изберете между 1 и 100 поръчки.", en: "Select between 1 and 100 orders." },
    "err.invoice_not_applicable" => {
        bg: "За тази поръчка не може да се издаде фактура (само за юридически лица).",
        en: "No invoice can be issued for this order (legal entities only)."
    },
}
