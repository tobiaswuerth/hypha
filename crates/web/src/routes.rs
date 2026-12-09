use std::path::{Path, PathBuf};

use hypha_app::{
    CLI_LEASE_SECONDS, Call, Census, Edit, Setting, Spawned, adopt, arrange, arrange_default, arranged, delist, detail,
    enlist, flowing, ignored, keep, known, offered, perform, processes, reset, roles, scheduler, snapshot, trace,
    unarrange, verb,
};
use hypha_domain::answers::{Code, Failure};
use serde_json::{Value, json};

use crate::flowed::flowed;
use crate::http::{Asked, JSON, Reply};
use crate::json::{arguments, defaulted, pictured, role, stamped, template, traced};
use crate::layouts::{checked, chosen};
use crate::page::{
    ACTS, AGENTS_STYLE, API, APP, ARRANGE, BAR, BOARD, BOXES, CELLS, DETAIL, DIGEST, DOCK, DOCK_STYLE, DRAG, DRAW,
    DUMMIES, EVENTS, FIGURES, FLOW_STYLE, FLOWACTS, FLOWCHART, FLOWVIEW, FOLDS, FRAME, GATHER, GLYPHS, GRAPH, HIDING,
    HOMES, ICON, INDEX, LANES, LAYERED, LISTS, LISTS_STYLE, MAIN, MAP, MODEL, NEST, NODE_STYLE, NODETAB, NOTES, ORDER,
    PACK, PANELS, PINNING, PLACE, PROJECTS, RANK, ROUTE, ROWS, RUNS, SETTINGS, SETTINGS_STYLE, SHAPES, SHEET, SHELL,
    SIGHT, STORED, STYLE, TILES, TRACES, WIRE_STYLE, ZONES,
};

pub const LOOPBACK: &str = "127.0.0.1";
pub const HELLO: &str = "/api/hello";
pub const LOOK: &str = "/api/look";
pub const SHOW: &str = "/api/show";
pub const OPEN: &str = "/api/open";
pub const FORGET: &str = "/api/forget";
pub const DO: &str = "/api/do";
pub const TRACE: &str = "/api/trace";
pub const ROLES: &str = "/api/roles";
pub const ROLE: &str = "/api/role";
pub const TEMPLATES: &str = "/api/templates";
pub const ARRANGEMENTS: &str = "/api/arrangement";
pub const ARRANGEMENT_KEEP: &str = "/api/arrangement-keep";
pub const ARRANGEMENT_DEFAULT: &str = "/api/arrangement-default";
pub const ARRANGEMENT_RESET: &str = "/api/arrangement-reset";
pub const FLOW: &str = "/api/flow";
pub const QUIT: &str = "/api/quit";
pub const DRIVE_DEFAULT: &str = "/api/drive-default";
pub const CALLS: [&str; 17] = [
    HELLO,
    LOOK,
    SHOW,
    OPEN,
    FORGET,
    DO,
    TRACE,
    ROLES,
    ROLE,
    TEMPLATES,
    ARRANGEMENTS,
    ARRANGEMENT_KEEP,
    ARRANGEMENT_DEFAULT,
    ARRANGEMENT_RESET,
    FLOW,
    QUIT,
    DRIVE_DEFAULT,
];
pub const HTML: &str = "text/html; charset=utf-8";
pub const SCRIPT: &str = "text/javascript; charset=utf-8";
pub const CSS: &str = "text/css; charset=utf-8";
pub const SVG: &str = "image/svg+xml";
pub const PAGES: [(&str, &str, &str); 64] = [
    ("/", HTML, INDEX),
    ("/main.js", SCRIPT, MAIN),
    ("/app.js", SCRIPT, APP),
    ("/acts.js", SCRIPT, ACTS),
    ("/api.js", SCRIPT, API),
    ("/arrange.js", SCRIPT, ARRANGE),
    ("/drag.js", SCRIPT, DRAG),
    ("/draw.js", SCRIPT, DRAW),
    ("/lists.js", SCRIPT, LISTS),
    ("/projects.js", SCRIPT, PROJECTS),
    ("/figures.js", SCRIPT, FIGURES),
    ("/flow.js", SCRIPT, FLOWVIEW),
    ("/flowacts.js", SCRIPT, FLOWACTS),
    ("/settings.js", SCRIPT, SETTINGS),
    ("/bar.js", SCRIPT, BAR),
    ("/flowchart.js", SCRIPT, FLOWCHART),
    ("/frame.js", SCRIPT, FRAME),
    ("/detail.js", SCRIPT, DETAIL),
    ("/nodetab.js", SCRIPT, NODETAB),
    ("/tiles.js", SCRIPT, TILES),
    ("/stored.js", SCRIPT, STORED),
    ("/zones.js", SCRIPT, ZONES),
    ("/hiding.js", SCRIPT, HIDING),
    ("/graph.js", SCRIPT, GRAPH),
    ("/nest.js", SCRIPT, NEST),
    ("/dummies.js", SCRIPT, DUMMIES),
    ("/cells.js", SCRIPT, CELLS),
    ("/homes.js", SCRIPT, HOMES),
    ("/layered.js", SCRIPT, LAYERED),
    ("/notes.js", SCRIPT, NOTES),
    ("/order.js", SCRIPT, ORDER),
    ("/place.js", SCRIPT, PLACE),
    ("/rank.js", SCRIPT, RANK),
    ("/route.js", SCRIPT, ROUTE),
    ("/shapes.js", SCRIPT, SHAPES),
    ("/boxes.js", SCRIPT, BOXES),
    ("/lanes.js", SCRIPT, LANES),
    ("/map.js", SCRIPT, MAP),
    ("/folds.js", SCRIPT, FOLDS),
    ("/gather.js", SCRIPT, GATHER),
    ("/pack.js", SCRIPT, PACK),
    ("/sight.js", SCRIPT, SIGHT),
    ("/glyphs.js", SCRIPT, GLYPHS),
    ("/sheet.js", SCRIPT, SHEET),
    ("/panels.js", SCRIPT, PANELS),
    ("/digest.js", SCRIPT, DIGEST),
    ("/events.js", SCRIPT, EVENTS),
    ("/dock.js", SCRIPT, DOCK),
    ("/pinning.js", SCRIPT, PINNING),
    ("/traces.js", SCRIPT, TRACES),
    ("/model.js", SCRIPT, MODEL),
    ("/rows.js", SCRIPT, ROWS),
    ("/runs.js", SCRIPT, RUNS),
    ("/style.css", CSS, STYLE),
    ("/shell.css", CSS, SHELL),
    ("/lists.css", CSS, LISTS_STYLE),
    ("/agents.css", CSS, AGENTS_STYLE),
    ("/node.css", CSS, NODE_STYLE),
    ("/board.css", CSS, BOARD),
    ("/dock.css", CSS, DOCK_STYLE),
    ("/flow.css", CSS, FLOW_STYLE),
    ("/wires.css", CSS, WIRE_STYLE),
    ("/settings.css", CSS, SETTINGS_STYLE),
    ("/icon.svg", SVG, ICON),
];

#[derive(Debug, Clone)]
pub struct Door {
    pub directory: PathBuf,
    pub registry: PathBuf,
    pub port: u16,
    pub token: String,
    pub beat: u64,
    pub clock: fn() -> i64,
    pub entropy: fn() -> u64,
    pub census: Census,
    pub listing: fn() -> Vec<Spawned>,
}

#[must_use]
pub fn respond(asked: &Asked, door: &Door) -> Reply {
    let hosts = [format!("{LOOPBACK}:{}", door.port), format!("localhost:{}", door.port)];
    if !asked.host.as_ref().is_some_and(|host| hosts.contains(host)) {
        let message = format!("address this view as http://{LOOPBACK}:{}/", door.port);
        return Reply::refused(403, "Forbidden", &message);
    }
    let path = asked.path.split('?').next().unwrap_or_default();
    match asked.method.as_str() {
        "GET" => page(path),
        "POST" => called(path, asked, door),
        _ => Reply::refused(405, "Method Not Allowed", "use GET for pages and POST for calls"),
    }
}

fn page(path: &str) -> Reply {
    let found = PAGES.iter().find(|(at, ..)| *at == path);
    found.map_or_else(
        || missing(path),
        |(_, kind, text)| Reply::new(200, "OK", kind, (*text).to_owned()),
    )
}

fn called(path: &str, asked: &Asked, door: &Door) -> Reply {
    if asked.token.as_deref() != Some(format!("Bearer {}", door.token).as_str()) {
        return Reply::refused(
            401,
            "Unauthorized",
            "open the address hypha serve printed, with its #token",
        );
    }
    let Some(body) = asked.body.as_ref() else {
        return Reply::refused(400, "Bad Request", "send a JSON object, like {\"folder\": \"...\"}");
    };
    let now = (door.clock)();
    let answer = match path {
        HELLO => hello(door),
        LOOK => looked(body, now),
        SHOW => shown(body, now),
        OPEN => opened(body, door, now),
        FORGET => folder(body)
            .and_then(|folder| delist(&door.registry, &folder))
            .map(|projects| json!({ "projects": listed(&projects) })),
        DO => done(body, door, now),
        TRACE => followed(body, door, now),
        ROLES => folder(body)
            .and_then(|folder| Ok((roles(&folder)?, ignored(&folder)?)))
            .map(|(roles, ignored)| json!({ "roles": roles.iter().map(role).collect::<Vec<Value>>(), "ignored": ignored })),
        ROLE => edited(body),
        TEMPLATES => offered(&door.registry).map(|offered| {
            let listed: Vec<Value> = offered.templates.iter().map(template).collect();
            json!({ "templates": listed, "problem": offered.problem })
        }),
        ARRANGEMENTS => folder(body).and_then(|folder| arrangement(&folder, door)),
        ARRANGEMENT_KEEP => laid(body)
            .and_then(|text| arrange(&folder(body)?, &text))
            .map(|()| json!({ "text": "kept the layout of this project in .hypha/layout.json" })),
        ARRANGEMENT_DEFAULT => laid(body)
            .and_then(|text| arrange_default(&door.registry, &text))
            .map(|()| json!({ "text": "kept this layout as the default of every project without its own" })),
        ARRANGEMENT_RESET => folder(body).and_then(|folder| {
            unarrange(&folder)?;
            arrangement(&folder, door)
        }),
        DRIVE_DEFAULT => scheduler(&home(door)).map(|found| json!({ "default": found.as_ref().map(defaulted) })),
        FLOW => folder(body)
            .and_then(|folder| flowing(&setting(folder, door), now, door.beat))
            .map(|flowing| flowed(&flowing)),
        QUIT => {
            let message = json!({ "text": "stopped: run hypha serve to start the view again" });
            return Reply {
                stop: true,
                ..Reply::json(&message)
            };
        }
        _ => return missing(path),
    };
    answer.map_or_else(|failure| failed(&failure), |value| Reply::json(&value))
}

fn looked(body: &Value, now: i64) -> Result<Value, Failure> {
    let mut seen = pictured(&snapshot(&folder(body)?, now)?);
    let stamp = stamped(&seen);
    let seq = seen.get("seq").cloned().unwrap_or_default();
    if body.get("stamp").and_then(Value::as_str) == Some(stamp.as_str()) && body.get("seq") == Some(&seq) {
        return Ok(json!({ "unchanged": true, "seq": seq }));
    }
    seen.as_object_mut().into_iter().for_each(|fields| {
        fields.insert("stamp".to_owned(), json!(stamp));
    });
    Ok(seen)
}

fn hello(door: &Door) -> Result<Value, Failure> {
    Ok(json!({
        "folder": door.directory.display().to_string(),
        "version": env!("CARGO_PKG_VERSION"),
        "projects": listed(&known(&door.registry)?),
    }))
}

fn listed(projects: &[PathBuf]) -> Vec<String> {
    projects.iter().map(|project| project.display().to_string()).collect()
}

fn shown(body: &Value, now: i64) -> Result<Value, Failure> {
    let text = detail(&folder(body)?, text(body, "id"), now)?;
    Ok(json!({ "text": text }))
}

fn opened(body: &Value, door: &Door, now: i64) -> Result<Value, Failure> {
    let seen = snapshot(&folder(body)?, now)?;
    let took = adopt(&seen.project, &home(door))?;
    let projects = enlist(&door.registry, &seen.project)?;
    Ok(json!({ "project": seen.project.display().to_string(), "projects": listed(&projects), "took": took }))
}

fn done(body: &Value, door: &Door, now: i64) -> Result<Value, Failure> {
    let name = text(body, "verb");
    let Some(verb) = verb(name) else {
        let message = format!("{name:?} is no command: run hypha --help for the list");
        return Err(Failure::new(Code::Argument, message));
    };
    let setting = setting(folder(body)?, door);
    let given = arguments(body.get("arguments").unwrap_or(&Value::Null))?;
    let text = perform(verb, &Call::new(setting, now, (door.entropy)(), given))?;
    Ok(json!({ "text": text }))
}

fn setting(directory: PathBuf, door: &Door) -> Setting {
    Setting {
        directory,
        agent: None,
        role: None,
        lease: CLI_LEASE_SECONDS,
        run_end: None,
        home: home(door),
    }
}

fn home(door: &Door) -> PathBuf {
    door.registry.parent().map_or_else(PathBuf::new, Path::to_path_buf)
}

fn followed(body: &Value, door: &Door, now: i64) -> Result<Value, Failure> {
    let job = body.get("run").and_then(Value::as_i64).unwrap_or_default();
    let from = body.get("from").and_then(Value::as_u64).unwrap_or_default();
    let folder = folder(body)?;
    let read = trace(&folder, job, from)?;
    let running = processes(&folder, job, now, &door.census, door.listing)?;
    Ok(traced(&read, &running))
}

fn edited(body: &Value) -> Result<Value, Failure> {
    let folder = folder(body)?;
    let name = text(body, "name");
    if body.get("reset").and_then(Value::as_bool).unwrap_or_default() {
        return reset(&folder, name).map(|kept| role(&kept));
    }
    let edit = Edit {
        name: name.to_owned(),
        model: text(body, "model").to_owned(),
        arguments: text(body, "arguments").to_owned(),
        actions: text(body, "actions").to_owned(),
        minutes: text(body, "minutes").to_owned(),
        prompt: text(body, "prompt").to_owned(),
    };
    keep(&folder, &edit).map(|kept| role(&kept))
}

fn arrangement(folder: &Path, door: &Door) -> Result<Value, Failure> {
    let stored = arranged(folder, &door.registry)?;
    let found = chosen(stored.project.as_deref(), stored.default.as_deref());
    Ok(json!({ "layout": found.layout, "source": found.source, "message": found.message }))
}

fn laid(body: &Value) -> Result<String, Failure> {
    checked(body.get("layout").unwrap_or(&Value::Null)).map_err(|problem| {
        let message = format!("the layout is refused: {problem}: reload the page and arrange it again");
        Failure::new(Code::Argument, message)
    })
}

fn text<'body>(body: &'body Value, name: &str) -> &'body str {
    body.get(name).and_then(Value::as_str).unwrap_or_default()
}

fn folder(body: &Value) -> Result<PathBuf, Failure> {
    let given = text(body, "folder");
    let folder = Path::new(given.trim());
    if folder.is_absolute() {
        return Ok(folder.to_path_buf());
    }
    let message = format!("{given:?} is no full path to a folder: give one like C:\\work\\shop or /home/me/shop");
    Err(Failure::new(Code::Argument, message))
}

fn failed(failure: &Failure) -> Reply {
    let body = json!({ "error": failure.message, "code": failure.code.name() });
    Reply::new(422, "Unprocessable Content", JSON, body.to_string())
}

fn missing(path: &str) -> Reply {
    Reply::refused(404, "Not Found", &format!("no page or call {path}"))
}
