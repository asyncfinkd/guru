//! Activity log wording (TECH.md «Activity log»): turn an API request into a short,
//! plain-language sentence that anyone can read, e.g.
//! «Иван Петров — создание цели (успешно)».
//!
//! Pure: the HTTP layer passes the method, the matched route template and the status.

/// Who made the request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Actor<'a> {
    User { name: &'a str, email: &'a str },
    Guest,
}

/// A recognised API action: stable machine slug + what the person did, in plain words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action {
    pub slug: &'static str,
    pub what: &'static str,
}

/// Map `METHOD` + route template (as axum matched it, e.g. `/api/projects/{id}`) to an action.
/// Unknown pairs get a generic description so nothing goes unlogged.
pub fn action_for(method: &str, route: Option<&str>) -> Action {
    let route = route.unwrap_or("");
    let route = route.strip_prefix("/api").unwrap_or(route);
    let a = |slug, what| Action { slug, what };
    match (method, route) {
        ("POST", "/auth/register") => a("auth.register", "регистрация"),
        ("POST", "/auth/login") => a("auth.login", "вход в систему"),
        ("POST", "/auth/logout") => a("auth.logout", "выход из системы"),
        ("GET", "/auth/me") => a("auth.me", "проверка, кто вошёл в систему"),

        ("GET", "/gates") => a("gates.list", "просмотр списка этапов (гейтов)"),

        ("GET", "/projects") => a("projects.list", "просмотр списка проектов"),
        ("POST", "/projects") => a("projects.create", "создание проекта"),
        ("GET", "/projects/{id}") => a("projects.view", "открытие проекта"),
        ("PATCH", "/projects/{id}") => a("projects.update", "изменение проекта"),

        ("GET", "/projects/{id}/profile") => a("profile.view", "просмотр паспорта проекта"),
        ("PUT", "/projects/{id}/profile") => a("profile.save", "сохранение паспорта проекта"),
        ("GET", "/projects/{id}/catalog") => a("catalog.view", "просмотр каталога продуктов"),
        ("GET", "/projects/{id}/starting-point/status") => a(
            "starting_point.status",
            "просмотр готовности «Точки старта»",
        ),
        ("POST", "/projects/{id}/categories") => a("category.create", "создание категории"),
        ("PATCH", "/projects/{id}/categories/{category_id}") => {
            a("category.rename", "переименование категории")
        }
        ("DELETE", "/projects/{id}/categories/{category_id}") => {
            a("category.delete", "удаление категории")
        }
        ("POST", "/projects/{id}/products") => a("product.create", "добавление продукта"),
        ("PATCH", "/projects/{id}/products/{product_id}") => {
            a("product.update", "изменение продукта")
        }
        ("DELETE", "/projects/{id}/products/{product_id}") => {
            a("product.delete", "удаление продукта")
        }

        ("GET", "/projects/{id}/goals") => a("goals.list", "просмотр целей проекта"),
        ("POST", "/projects/{id}/goals") => a("goal.create", "создание цели"),
        ("PATCH", "/projects/{id}/goals/{goal_id}") => a("goal.update", "изменение цели"),
        ("POST", "/projects/{id}/goals/{goal_id}/primary") => {
            a("goal.make_primary", "назначение главной цели")
        }
        ("POST", "/projects/{id}/goals/{goal_id}/archive") => {
            a("goal.archive", "перенос цели в архив")
        }
        ("POST", "/projects/{id}/goals/{goal_id}/restore") => {
            a("goal.restore", "возврат цели из архива")
        }
        ("GET", "/projects/{id}/economics") => a("economics.view", "просмотр экономики проекта"),
        ("PUT", "/projects/{id}/economics") => a("economics.save", "сохранение экономики проекта"),

        ("GET", "/projects/{id}/brand-purpose") => a("brand_purpose.view", "просмотр цели бренда"),
        ("PUT", "/projects/{id}/brand-purpose") => {
            a("brand_purpose.save", "сохранение цели бренда")
        }

        ("GET", _) => a("other.read", "запрос данных"),
        ("OPTIONS", _) => a("other.preflight", "служебный запрос браузера"),
        _ => a("other.write", "изменение данных"),
    }
}

/// Plain-language reason for a non-success status.
pub fn status_reason(status: u16) -> Option<&'static str> {
    Some(match status {
        200..=399 => return None,
        400 | 422 => "неверно заполнены данные",
        401 => "нужно войти в систему",
        403 => "нет доступа",
        404 => "не найдено",
        408 => "сервер слишком долго отвечал",
        409 => "данные уже изменил кто-то другой",
        412 | 428 => "устаревшая версия данных",
        413 => "слишком большой запрос",
        429 => "слишком много запросов, нужно подождать",
        500..=599 => "ошибка на сервере",
        _ => "ошибка",
    })
}

/// The sentence stored in `activity_log.message`:
/// «{кто} — {что} (успешно)» or «{кто} — {что} (не удалось: {почему})».
pub fn message(actor: &Actor<'_>, action: &Action, status: u16) -> String {
    let who = match actor {
        Actor::User { name, email } => format!("{name} ({email})"),
        Actor::Guest => "Гость".to_owned(),
    };
    match status_reason(status) {
        None => format!("{who} — {} (успешно)", action.what),
        Some(why) => format!("{who} — {} (не удалось: {why})", action.what),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_log_action_known_route() {
        let a = action_for("POST", Some("/api/projects/{id}/goals"));
        assert_eq!(a.slug, "goal.create");
        assert_eq!(a.what, "создание цели");
        assert_eq!(
            action_for("GET", Some("/api/projects")).slug,
            "projects.list"
        );
    }

    #[test]
    fn activity_log_action_unknown_route_still_described() {
        assert_eq!(action_for("GET", None).slug, "other.read");
        assert_eq!(action_for("DELETE", Some("/api/nope")).slug, "other.write");
    }

    #[test]
    fn activity_log_message_success() {
        let actor = Actor::User {
            name: "Иван Петров",
            email: "ivan@example.com",
        };
        let a = action_for("POST", Some("/api/projects"));
        assert_eq!(
            message(&actor, &a, 201),
            "Иван Петров (ivan@example.com) — создание проекта (успешно)"
        );
    }

    #[test]
    fn activity_log_message_failure() {
        let a = action_for("GET", Some("/api/projects"));
        assert_eq!(
            message(&Actor::Guest, &a, 401),
            "Гость — просмотр списка проектов (не удалось: нужно войти в систему)"
        );
        assert_eq!(status_reason(409), Some("данные уже изменил кто-то другой"));
        assert_eq!(status_reason(503), Some("ошибка на сервере"));
        assert_eq!(status_reason(204), None);
    }
}
