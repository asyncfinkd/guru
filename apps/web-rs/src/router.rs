use leptos::prelude::*;
use leptos_router::{
    components::{ParentRoute, Route, Router, Routes},
    path,
};

use crate::routes::{
    GateRoute, LoginRoute, NotFoundRoute, PassportRoute, ProjectIndexRoute, ProjectLayout,
    ProjectsRoute, RegisterRoute,
};

#[component]
pub fn AppRouter() -> impl IntoView {
    view! {
        <Router>
            <Routes fallback=NotFoundRoute>
                <Route path=path!("/") view=ProjectsRoute />
                <Route path=path!("/login") view=LoginRoute />
                <Route path=path!("/register") view=RegisterRoute />
                <ParentRoute path=path!("/projects/:projectId") view=ProjectLayout>
                    <Route path=path!("") view=ProjectIndexRoute />
                    <Route path=path!("passport") view=PassportRoute />
                    <Route path=path!("gates/:gateSlug") view=GateRoute />
                </ParentRoute>
            </Routes>
        </Router>
    }
}
