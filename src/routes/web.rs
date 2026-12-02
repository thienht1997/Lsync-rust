use laravel::prelude::*;

use crate::http::handlers::{gate_attempts, not_ported, port_status};

pub fn routes(route: &mut Router) {
    route.get("/", port_status::index);
    route.post("/ls-auth-check", gate_attempts::store);

    route.fallback(not_ported::show);
}
