//! Activity log wording (TECH.md «Activity log»): turn an API request into a short,
//! plain-language sentence that anyone can read, e.g.
//! «გიორგი ბერიძე — მიზნის შექმნა (წარმატებით)».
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
        ("POST", "/auth/register") => a("auth.register", "რეგისტრაცია"),
        ("POST", "/auth/login") => a("auth.login", "სისტემაში შესვლა"),
        ("POST", "/auth/logout") => a("auth.logout", "სისტემიდან გასვლა"),
        ("GET", "/auth/me") => a("auth.me", "შემოწმება, ვინ არის შესული სისტემაში"),

        ("GET", "/gates") => a("gates.list", "ეტაპების (გეითების) სიის ნახვა"),

        ("GET", "/projects") => a("projects.list", "პროექტების სიის ნახვა"),
        ("POST", "/projects") => a("projects.create", "პროექტის შექმნა"),
        ("GET", "/projects/{id}") => a("projects.view", "პროექტის გახსნა"),
        ("PATCH", "/projects/{id}") => a("projects.update", "პროექტის შეცვლა"),

        ("GET", "/projects/{id}/profile") => a("profile.view", "პროექტის პასპორტის ნახვა"),
        ("PUT", "/projects/{id}/profile") => a("profile.save", "პროექტის პასპორტის შენახვა"),
        ("GET", "/projects/{id}/catalog") => a("catalog.view", "პროდუქტების კატალოგის ნახვა"),
        ("GET", "/projects/{id}/starting-point/status") => a(
            "starting_point.status",
            "«საწყისი წერტილის» მზადყოფნის ნახვა",
        ),
        ("POST", "/projects/{id}/categories") => a("category.create", "კატეგორიის შექმნა"),
        ("PATCH", "/projects/{id}/categories/{category_id}") => {
            a("category.rename", "კატეგორიის სახელის შეცვლა")
        }
        ("DELETE", "/projects/{id}/categories/{category_id}") => {
            a("category.delete", "კატეგორიის წაშლა")
        }
        ("POST", "/projects/{id}/products") => a("product.create", "პროდუქტის დამატება"),
        ("PATCH", "/projects/{id}/products/{product_id}") => {
            a("product.update", "პროდუქტის შეცვლა")
        }
        ("DELETE", "/projects/{id}/products/{product_id}") => {
            a("product.delete", "პროდუქტის წაშლა")
        }

        ("GET", "/projects/{id}/goals") => a("goals.list", "პროექტის მიზნების ნახვა"),
        ("POST", "/projects/{id}/goals") => a("goal.create", "მიზნის შექმნა"),
        ("PATCH", "/projects/{id}/goals/{goal_id}") => a("goal.update", "მიზნის შეცვლა"),
        ("POST", "/projects/{id}/goals/{goal_id}/primary") => {
            a("goal.make_primary", "მთავარი მიზნის არჩევა")
        }
        ("POST", "/projects/{id}/goals/{goal_id}/archive") => {
            a("goal.archive", "მიზნის არქივში გადატანა")
        }
        ("POST", "/projects/{id}/goals/{goal_id}/restore") => {
            a("goal.restore", "მიზნის არქივიდან დაბრუნება")
        }
        ("GET", "/projects/{id}/economics") => a("economics.view", "პროექტის ეკონომიკის ნახვა"),
        ("PUT", "/projects/{id}/economics") => a("economics.save", "პროექტის ეკონომიკის შენახვა"),

        ("GET", "/projects/{id}/brand-purpose") => a("brand_purpose.view", "ბრენდის მიზნის ნახვა"),
        ("PUT", "/projects/{id}/brand-purpose") => {
            a("brand_purpose.save", "ბრენდის მიზნის შენახვა")
        }

        ("GET", _) => a("other.read", "მონაცემების მოთხოვნა"),
        ("OPTIONS", _) => a("other.preflight", "ბრაუზერის სერვისული მოთხოვნა"),
        _ => a("other.write", "მონაცემების შეცვლა"),
    }
}

/// Plain-language reason for a non-success status.
pub fn status_reason(status: u16) -> Option<&'static str> {
    Some(match status {
        200..=399 => return None,
        400 | 422 => "მონაცემები არასწორადაა შევსებული",
        401 => "საჭიროა სისტემაში შესვლა",
        403 => "წვდომა არ არის",
        404 => "ვერ მოიძებნა",
        408 => "სერვერმა ძალიან დიდხანს უპასუხა",
        409 => "მონაცემები უკვე სხვამ შეცვალა",
        412 | 428 => "მონაცემების ძველი ვერსია",
        413 => "მოთხოვნა ძალიან დიდია",
        429 => "ძალიან ბევრი მოთხოვნაა, საჭიროა მოცდა",
        500..=599 => "შეცდომა სერვერზე",
        _ => "შეცდომა",
    })
}

/// The sentence stored in `activity_log.message`:
/// «{ვინ} — {რა} (წარმატებით)» or «{ვინ} — {რა} (ვერ მოხერხდა: {რატომ})».
pub fn message(actor: &Actor<'_>, action: &Action, status: u16) -> String {
    let who = match actor {
        Actor::User { name, email } => format!("{name} ({email})"),
        Actor::Guest => "სტუმარი".to_owned(),
    };
    match status_reason(status) {
        None => format!("{who} — {} (წარმატებით)", action.what),
        Some(why) => format!("{who} — {} (ვერ მოხერხდა: {why})", action.what),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_log_action_known_route() {
        let a = action_for("POST", Some("/api/projects/{id}/goals"));
        assert_eq!(a.slug, "goal.create");
        assert_eq!(a.what, "მიზნის შექმნა");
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
            name: "გიორგი ბერიძე",
            email: "giorgi@example.com",
        };
        let a = action_for("POST", Some("/api/projects"));
        assert_eq!(
            message(&actor, &a, 201),
            "გიორგი ბერიძე (giorgi@example.com) — პროექტის შექმნა (წარმატებით)"
        );
    }

    #[test]
    fn activity_log_message_failure() {
        let a = action_for("GET", Some("/api/projects"));
        assert_eq!(
            message(&Actor::Guest, &a, 401),
            "სტუმარი — პროექტების სიის ნახვა (ვერ მოხერხდა: საჭიროა სისტემაში შესვლა)"
        );
        assert_eq!(status_reason(409), Some("მონაცემები უკვე სხვამ შეცვალა"));
        assert_eq!(status_reason(503), Some("შეცდომა სერვერზე"));
        assert_eq!(status_reason(204), None);
    }
}
