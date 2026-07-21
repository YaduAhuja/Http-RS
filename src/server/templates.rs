pub const DEFAULT_HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/default.html"
));
pub const NOT_FOUND_HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/not_found.html"
));

pub const FORBIDDEN_HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/forbidden.html"
));

pub const INTERNAL_SERVER_ERROR_HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/internal_server_error.html"
));
