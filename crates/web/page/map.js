import { chosenGoal, focusable, foldsOf, focused, opened, shownOf, subgoals } from './folds.js';
import { nesting } from './homes.js';
import { bodySize, drawMap, PLACES, sketch } from './sheet.js';
import { FOLD, TASK } from './shapes.js';

/** @typedef {import('./types.js').View} View */
/** @typedef {import('./types.js').Snapshot} Snapshot */
/** @typedef {import('./types.js').Place} Place */
/** @typedef {import('./types.js').Shown} Shown */

const SHOWS = 'hypha.map:';
const HALF = 2;
const PAIR = 2;
const AROUND = 40;

/**
 * @param {Storage} storage
 * @param {string} project
 * @returns {Record<string, Place>}
 */
function placed(storage, project) {
  try {
    const kept = JSON.parse(storage.getItem(`${PLACES}${project}`) ?? '{}');
    const whole = Object.entries(kept).filter(
      ([, at]) => Array.isArray(at) && at.length === PAIR && at.every(Number.isFinite),
    );
    return Object.fromEntries(whole);
  } catch {
    return {};
  }
}

/**
 * @param {Storage} storage
 * @param {string} project
 */
function shownAt(storage, project) {
  return shownOf(storage.getItem(`${SHOWS}${project}`));
}

/**
 * @param {View} view
 * @param {string} project
 */
function unplace(view, project) {
  view.host.localStorage.removeItem(`${PLACES}${project}`);
  view.host.localStorage.removeItem(`${SHOWS}${project}`);
}

/** @param {View} view */
function tidy(view) {
  Object.assign(view.state, { places: {}, frame: null, drag: null });
  view.host.localStorage.removeItem(`${PLACES}${view.state.current}`);
}

/**
 * @param {View} view
 * @param {{ x: number, y: number, width: number, height: number }} box
 */
function around(view, box) {
  const body = bodySize(view);
  const by = Math.max(1, (box.width + AROUND * PAIR) / body.width, (box.height + AROUND * PAIR) / body.height);
  const [width, height] = [body.width * by, body.height * by];
  view.state.frame = { x: box.x + (box.width - width) / HALF, y: box.y + (box.height - height) / HALF, width, height };
}

/** @param {View} view */
function keepShown(view) {
  view.host.localStorage.setItem(`${SHOWS}${view.state.current}`, JSON.stringify(view.state.shown));
}

/** @param {View} view */
function mapped(view) {
  return /** @type {Snapshot} */ (view.state.snapshot);
}

/**
 * @param {View} view
 * @param {(seen: Snapshot) => void} work
 */
function withMap(view, work) {
  const seen = view.state.snapshot;
  if (seen !== null) {
    work(seen);
  }
}

/**
 * @param {View} view
 * @param {Snapshot} seen
 * @param {Partial<Shown>} change
 */
function show(view, seen, change) {
  Object.assign(view.state.shown, change);
  keepShown(view);
  drawMap(view, seen);
}

/**
 * @param {View} view
 * @param {string} id
 */
function fold(view, id) {
  show(view, mapped(view), { folded: [...new Set([...view.state.shown.folded, id])] });
}

/**
 * @param {View} view
 * @param {string} id
 */
function unfold(view, id) {
  show(view, mapped(view), { folded: view.state.shown.folded.filter((one) => one !== id) });
}

/**
 * @param {View} view
 * @param {string} id
 */
function focusOn(view, id) {
  const seen = mapped(view);
  Object.assign(view.state.shown, { folded: opened(seen, view.state.shown.folded, id) });
  keepShown(view);
  const spot = sketch(view, seen).made.spots.find((each) => each.id === id && each.shape === TASK);
  if (spot !== undefined) {
    around(view, { x: spot.x, y: spot.y, width: 0, height: 0 });
  }
  drawMap(view, seen);
}

/**
 * @param {View} view
 * @param {string} id
 */
function centre(view, id) {
  const seen = mapped(view);
  const { made } = sketch(view, seen);
  const { goals, parent } = nesting(seen);
  const outer = foldsOf(goals, parent, view.state.shown.folded).get(id);
  const group = made.groups.find((each) => each.id === id);
  const shut = made.spots.find((each) => each.shape === FOLD && each.id === outer);
  if (group !== undefined) {
    around(view, group);
  } else if (shut !== undefined) {
    around(view, { x: shut.x, y: shut.y, width: 0, height: 0 });
  }
}

/** @param {View} view */
function focusGoal(view) {
  withMap(view, (seen) => {
    const goal = chosenGoal(seen, view.state.goal);
    if (focusable(seen, goal)) {
      Object.assign(view.state.shown, { folded: focused(seen, goal, view.state.shown.folded) });
      keepShown(view);
      view.state.frame = null;
      centre(view, goal);
      drawMap(view, seen);
    }
  });
}

/** @param {View} view */
function foldAll(view) {
  withMap(view, (seen) => show(view, seen, { folded: [...new Set([...view.state.shown.folded, ...subgoals(seen)])] }));
}

/** @param {View} view */
function unfoldAll(view) {
  withMap(view, (seen) => show(view, seen, { folded: [] }));
}

/** @param {View} view */
function toggleNotes(view) {
  withMap(view, (seen) => show(view, seen, { notes: !view.state.shown.notes }));
}

/** @param {View} view */
function togglePacked(view) {
  withMap(view, (seen) => {
    view.state.frame = null;
    show(view, seen, { packed: !view.state.shown.packed });
  });
}

/** @param {View} view */
function seeAll(view) {
  withMap(view, (seen) => {
    view.state.frame = null;
    drawMap(view, seen);
  });
}

export {
  centre,
  seeAll,
  focusGoal,
  focusOn,
  fold,
  foldAll,
  PLACES,
  placed,
  SHOWS,
  shownAt,
  tidy,
  toggleNotes,
  togglePacked,
  unfold,
  unfoldAll,
  unplace,
};
