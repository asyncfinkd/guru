//! Activity log (TECH.md «Activity log»): name each API request with a stable action slug.
//!
//! Pure: the HTTP layer passes the method and the matched route template.

/// Map `METHOD` + route template (as axum matched it, e.g. `/api/projects/{id}`) to an action slug.
/// Unknown pairs get a generic slug so nothing goes unlogged.
pub fn action_for(method: &str, route: Option<&str>) -> &'static str {
    let route = route.unwrap_or("");
    let route = route.strip_prefix("/api").unwrap_or(route);
    match (method, route) {
        ("POST", "/auth/register") => "auth.register",
        ("POST", "/auth/login") => "auth.login",
        ("POST", "/auth/logout") => "auth.logout",
        ("GET", "/auth/me") => "auth.me",

        ("GET", "/gates") => "gates.list",

        ("GET", "/projects") => "projects.list",
        ("POST", "/projects") => "projects.create",
        ("GET", "/projects/{id}") => "projects.view",
        ("PATCH", "/projects/{id}") => "projects.update",

        ("GET", "/projects/{id}/profile") => "profile.view",
        ("PUT", "/projects/{id}/profile") => "profile.save",
        ("GET", "/projects/{id}/catalog") => "catalog.view",
        ("GET", "/projects/{id}/starting-point/status") => "starting_point.status",
        ("POST", "/projects/{id}/categories") => "category.create",
        ("PATCH", "/projects/{id}/categories/{category_id}") => "category.rename",
        ("DELETE", "/projects/{id}/categories/{category_id}") => "category.delete",
        ("POST", "/projects/{id}/products") => "product.create",
        ("PATCH", "/projects/{id}/products/{product_id}") => "product.update",
        ("DELETE", "/projects/{id}/products/{product_id}") => "product.delete",

        ("GET", "/projects/{id}/goals") => "goals.list",
        ("POST", "/projects/{id}/goals") => "goal.create",
        ("PATCH", "/projects/{id}/goals/{goal_id}") => "goal.update",
        ("POST", "/projects/{id}/goals/{goal_id}/primary") => "goal.make_primary",
        ("POST", "/projects/{id}/goals/{goal_id}/archive") => "goal.archive",
        ("POST", "/projects/{id}/goals/{goal_id}/restore") => "goal.restore",
        ("GET", "/projects/{id}/economics") => "economics.view",
        ("PUT", "/projects/{id}/economics") => "economics.save",

        ("GET", "/projects/{id}/brand-purpose") => "brand_purpose.view",
        ("PUT", "/projects/{id}/brand-purpose") => "brand_purpose.save",

        ("GET", "/projects/{id}/segments") => "segments.list",
        ("POST", "/projects/{id}/segments") => "segment.create",
        ("PATCH", "/projects/{id}/segments/{segment_id}") => "segment.update",
        ("POST", "/projects/{id}/segments/{segment_id}/primary") => "segment.make_primary",
        ("POST", "/projects/{id}/segments/{segment_id}/archive") => "segment.archive",
        ("POST", "/projects/{id}/segments/{segment_id}/restore") => "segment.restore",

        ("GET", "/projects/{id}/products/{product_id}/goal") => "product_goal.view",
        ("PUT", "/projects/{id}/products/{product_id}/goal") => "product_goal.save",
        ("GET", "/projects/{id}/products/{product_id}/foundation") => "product_foundation.view",
        ("GET", "/projects/{id}/product-selection") => "product_selection.view",
        ("PUT", "/projects/{id}/product-selection") => "product_selection.save",

        ("GET", _) => "other.read",
        ("OPTIONS", _) => "other.preflight",
        _ => "other.write",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_log_action_known_route() {
        assert_eq!(
            action_for("POST", Some("/api/projects/{id}/goals")),
            "goal.create"
        );
        assert_eq!(action_for("GET", Some("/api/projects")), "projects.list");
    }

    #[test]
    fn activity_log_action_unknown_route_still_named() {
        assert_eq!(action_for("GET", None), "other.read");
        assert_eq!(action_for("DELETE", Some("/api/nope")), "other.write");
    }
}
