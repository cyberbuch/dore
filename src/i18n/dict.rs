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
    "err.validation" => { bg: "Моля, поправете отбелязаните полета.", en: "Please fix the highlighted fields." },
    "err.generic" => {
        bg: "Нещо се обърка. Опитайте отново.",
        en: "Something went wrong. Please try again."
    },

    // Начална страница
    "home.hero.title" => {
        bg: "Онлайн магазин, който работи за вас",
        en: "An online store that works for you"
    },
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
}
