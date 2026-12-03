mod http;
mod json;
mod page;
mod routes;
mod serve;

pub use http::{Asked, GUARDS, HEAD_END, JSON, MOST_BYTES, Reply, parse};
pub use json::pictured;
pub use page::{API, APP, BOARD, DRAW, ICON, INDEX, MAIN, MODEL, SCRIPTS, STYLE};
pub use routes::{
    CALLS, CREATE, CSS, Door, HELLO, HTML, LAUNCH, LOOK, LOOPBACK, Launcher, PAGES, QUIT, SCRIPT, SHOW, STOPPING, SVG,
    respond,
};
pub use serve::{CHUNK, LEAST_PULSE, PATIENCE_SECONDS, Pulse, Web, open};
