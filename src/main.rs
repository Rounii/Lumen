use dioxus::prelude::*;

const CSS: &str = include_str!("../assets/main.css");

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Search,
    Favorites,
    Profile,
    Detail,
    Player,
    Settings,
    Login,
    Register,
    Profiles,
}

#[derive(Clone, PartialEq)]
struct Film {
    title: &'static str,
    year: &'static str,
    genre: &'static str,
    duration: &'static str,
    color: &'static str,
    description: &'static str,
}

const FILMS: [Film; 6] = [
    Film { title: "Северный ветер", year: "2026", genre: "Приключения", duration: "2 ч 04 мин", color: "blue", description: "Экспедиция отправляется за горизонт, где начинается история, которую никто не ожидал." },
    Film { title: "Орбита", year: "2026", genre: "Фантастика", duration: "1 ч 52 мин", color: "red", description: "Экипаж дальней станции получает сигнал, отправленный ими самими из будущего." },
    Film { title: "Тихая гавань", year: "2025", genre: "Драма", duration: "1 ч 48 мин", color: "green", description: "Небольшой приморский город хранит истории, которые меняют судьбы." },
    Film { title: "Красный маяк", year: "2026", genre: "Триллер", duration: "1 ч 46 мин", color: "purple", description: "Свет маяка появляется в тумане там, где давно никто не живёт." },
    Film { title: "Эхо", year: "2025", genre: "Детектив", duration: "1 ч 58 мин", color: "gold", description: "Старое сообщение становится ключом к загадке прошлого." },
    Film { title: "Долгий путь", year: "2026", genre: "Приключения", duration: "2 сезона", color: "teal", description: "Путешествие, которое начинается с одного сигнала и меняет всё." },
];

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut page = use_signal(|| Page::Home);
    let mut selected = use_signal(|| 1usize);
    let mut search = use_signal(String::new);
    let mut favorites = use_signal(Vec::<String>::new());
    let mut season = use_signal(|| 1usize);

    let active_film = FILMS[selected().min(FILMS.len() - 1)].clone();
    let active_title = active_film.title.to_string();
    let filtered: Vec<Film> = FILMS.iter()
        .filter(|f| f.title.to_lowercase().contains(&search().to_lowercase()))
        .cloned()
        .collect();

    rsx! {
        style { "{CSS}" }
        div { class: "app-shell",
            match page() {
                Page::Home => rsx! {
                    div { class: "page",
                        header { class: "brand", "ЛУМЕН" }
                        section { class: "hero hero-blue",
                            div { class: "hero-content",
                                div { class: "eyebrow", "ПРЕМЬЕРА НЕДЕЛИ" }
                                h1 { "Северный ветер" }
                                p { class: "meta", "2026 · Приключения · 2 ч 04 мин" }
                                div { class: "actions",
                                    button { class: "btn btn-primary", onclick: move |_| { selected.set(0); page.set(Page::Player); }, "▶ Смотреть" }
                                    button { class: "btn btn-secondary", onclick: move |_| { selected.set(0); page.set(Page::Player); }, "Трейлер" }
                                }
                            }
                        }
                        section { class: "section",
                            h2 { "Новинки" }
                            div { class: "horizontal-list",
                                for film in FILMS.iter().take(4) {
                                    PosterCard { film: film.clone(), onclick: move |_| { selected.set(FILMS.iter().position(|f| f.title == film.title).unwrap_or(0)); page.set(Page::Detail); } }
                                }
                            }
                        }
                        section { class: "section",
                            h2 { "Топ недели" }
                            div { class: "horizontal-list",
                                for film in FILMS.iter().skip(2) {
                                    PosterCard { film: film.clone(), onclick: move |_| { selected.set(FILMS.iter().position(|f| f.title == film.title).unwrap_or(0)); page.set(Page::Detail); } }
                                }
                            }
                        }
                    }
                },
                Page::Search => rsx! {
                    div { class: "page",
                        input { class: "search-input", placeholder: "Поиск фильмов и сериалов", value: "{search}", oninput: move |e| search.set(e.value()) }
                        div { class: "catalog-grid",
                            for film in filtered.iter() {
                                PosterCard { film: film.clone(), onclick: move |_| { selected.set(FILMS.iter().position(|f| f.title == film.title).unwrap_or(0)); page.set(Page::Detail); } }
                            }
                        }
                    }
                },
                Page::Favorites => rsx! {
                    div { class: "page",
                        h1 { "Избранное" }
                        if favorites().is_empty() {
                            p { class: "empty", "Здесь появятся фильмы, которые вы сохраните." }
                        } else {
                            div { class: "catalog-grid",
                                for film in FILMS.iter().filter(|f| favorites().contains(&f.title.to_string())) {
                                    PosterCard { film: film.clone(), onclick: move |_| { selected.set(FILMS.iter().position(|f| f.title == film.title).unwrap_or(0)); page.set(Page::Detail); } }
                                }
                            }
                        }
                    }
                },
                Page::Detail => rsx! {
                    div { class: "page detail-page",
                        button { class: "back", onclick: move |_| page.set(Page::Home), "← Назад" }
                        div { class: "detail-art {active_film.color}" }
                        h1 { "{active_film.title}" }
                        p { class: "meta", "{active_film.year} · {active_film.genre} · {active_film.duration}" }
                        p { class: "description", "{active_film.description}" }
                        div { class: "actions",
                            button { class: "btn btn-primary", onclick: move |_| page.set(Page::Player), "▶ Смотреть" }
                            button { class: "btn btn-secondary", onclick: move |_| page.set(Page::Player), "Трейлер" }
                        }
                        button {
                            class: "btn btn-secondary favorite-button",
                            onclick: move |_| {
                                let title = active_title.clone();
                                if favorites().contains(&title) {
                                    favorites.set(favorites().into_iter().filter(|x| x != &title).collect());
                                } else {
                                    favorites.write().push(title);
                                }
                            },
                            if favorites().contains(&active_film.title.to_string()) { "✓ В избранном" } else { "+ Избранное" }
                        }
                        if active_film.title == "Долгий путь" {
                            div { class: "season-tabs",
                                button { class: if season() == 1 { "btn btn-primary" } else { "btn btn-secondary" }, onclick: move |_| season.set(1), "Сезон 1" }
                                button { class: if season() == 2 { "btn btn-primary" } else { "btn btn-secondary" }, onclick: move |_| season.set(2), "Сезон 2" }
                            }
                            for (i, episode) in ["Сигнал", "Без связи", "Точка возврата"].iter().enumerate() {
                                div { class: "episode",
                                    div { class: "episode-thumb", "▶" }
                                    div { class: "episode-info",
                                        strong { "{i + 1}. {episode}" }
                                        span { "48 мин" }
                                    }
                                }
                            }
                        }
                    }
                },
                Page::Player => rsx! {
                    div { class: "page player-page",
                        button { class: "back", onclick: move |_| page.set(Page::Detail), "← Назад к фильму" }
                        div { class: "player-surface",
                            div { class: "player-mark", "L" }
                            strong { "{active_film.title}" }
                            p { "Видеоплеер LUMEN" }
                            span { class: "player-note", "Источник видео пока не подключён" }
                        }
                        h2 { "Воспроизведение" }
                        p { class: "muted", "Это экран плеера. Подключение легального видеоисточника и управление воспроизведением будут добавлены отдельным этапом." }
                    }
                },
                Page::Profile => rsx! {
                    div { class: "page",
                        h1 { "Аккаунт" }
                        div { class: "account-head",
                            div { class: "avatar", "Л" }
                            div { h2 { "Гость LUMEN" } p { class: "muted", "Войдите, чтобы настроить аккаунт" } }
                        }
                        button { class: "setting-row", onclick: move |_| page.set(Page::Login), "Войти в аккаунт" }
                        button { class: "setting-row", onclick: move |_| page.set(Page::Register), "Создать аккаунт" }
                        button { class: "setting-row", onclick: move |_| page.set(Page::Profiles), "Профили" }
                        button { class: "setting-row", onclick: move |_| page.set(Page::Settings), "Настройки" }
                    }
                },
                Page::Settings => rsx! {
                    div { class: "page",
                        button { class: "back", onclick: move |_| page.set(Page::Profile), "← Назад" }
                        h1 { "Настройки" }
                        for (label, value) in [("Качество видео", "Авто"), ("Язык озвучки", "Русский"), ("Субтитры", "Выкл."), ("Автовоспроизведение", "Вкл."), ("Уведомления", "Вкл."), ("О приложении", "LUMEN 0.1.0")] {
                            div { class: "setting-row", span { "{label}" } span { class: "muted", "{value}  ›" } }
                        }
                    }
                },
                Page::Login => rsx! {
                    AuthPage { title: "Вход в LUMEN", submit: "Войти", secondary: "Создать аккаунт", on_secondary: move |_| page.set(Page::Register), on_back: move |_| page.set(Page::Profile) }
                },
                Page::Register => rsx! {
                    AuthPage { title: "Регистрация", submit: "Создать аккаунт", secondary: "У меня есть аккаунт", on_secondary: move |_| page.set(Page::Login), on_back: move |_| page.set(Page::Profile) }
                },
                Page::Profiles => rsx! {
                    div { class: "page",
                        button { class: "back", onclick: move |_| page.set(Page::Profile), "← Назад" }
                        h1 { "Кто смотрит?" }
                        div { class: "profile-grid",
                            for (name, color) in [("Профиль 1", "blue"), ("Профиль 2", "red"), ("Детский", "green")] {
                                div { class: "profile-choice",
                                    div { class: "profile-avatar {color}", "Л" }
                                    strong { "{name}" }
                                }
                            }
                            div { class: "profile-choice",
                                div { class: "profile-avatar", "+" }
                                strong { "Добавить" }
                            }
                        }
                    }
                },
            }
            if matches!(page(), Page::Home | Page::Search | Page::Favorites | Page::Profile) {
                nav { class: "bottom-nav",
                    NavItem { label: "Главная", active: page() == Page::Home, onclick: move |_| page.set(Page::Home) }
                    NavItem { label: "Поиск", active: page() == Page::Search, onclick: move |_| page.set(Page::Search) }
                    NavItem { label: "Избранное", active: page() == Page::Favorites, onclick: move |_| page.set(Page::Favorites) }
                    NavItem { label: "Профиль", active: page() == Page::Profile, onclick: move |_| page.set(Page::Profile) }
                }
            }
        }
    }
}

#[component]
fn PosterCard(film: Film, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! {
        button { class: "poster-card {film.color}", onclick: move |e| onclick.call(e),
            span { "{film.title}" }
        }
    }
}

#[component]
fn NavItem(label: &'static str, active: bool, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! {
        button { class: if active { "nav-item active" } else { "nav-item" }, onclick: move |e| onclick.call(e), "{label}" }
    }
}

#[component]
fn AuthPage(
    title: &'static str,
    submit: &'static str,
    secondary: &'static str,
    on_secondary: EventHandler<MouseEvent>,
    on_back: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        div { class: "page auth-page",
            button { class: "back", onclick: move |e| on_back.call(e), "← Назад" }
            div { class: "auth-content",
                h1 { "{title}" }
                label { "Email" }
                input { class: "form-input", r#type: "email" }
                label { "Пароль" }
                input { class: "form-input", r#type: "password" }
                button { class: "btn btn-primary full-width", "{submit}" }
                button { class: "btn btn-secondary full-width", onclick: move |e| on_secondary.call(e), "{secondary}" }
                p { class: "muted small", "Демонстрационный интерфейс. Подключение авторизации будет добавлено на серверном этапе." }
            }
        }
    }
}
