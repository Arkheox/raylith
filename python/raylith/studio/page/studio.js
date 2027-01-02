// Raylith Studio: one page that sets a rock recipe and shows its thin section, computed by the engine on this computer.
// Every text shown comes from fr.json or en.json; every setting comes from the sheets of the keys (keys.json, sent by the server).
"use strict";

const $ = (s, root = document) => root.querySelector(s);
const $$ = (s, root = document) => [...root.querySelectorAll(s)];
const make = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text != null) e.textContent = text; return e; };

const ICONS = {
  new: '<path d="M14 3H6a1 1 0 0 0-1 1v16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V8z"/><path d="M14 3v5h5M12 11v6M9 14h6"/>',
  open: '<path d="M3 7a1 1 0 0 1 1-1h5l2 2h8a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z"/>',
  save: '<path d="M5 3h11l3 3v13a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M7 3v5h8V3M7 21v-7h10v7"/>',
  undo: '<path d="M9 14 4 9l5-5"/><path d="M4 9h10a6 6 0 0 1 0 12h-3"/>',
  redo: '<path d="m15 14 5-5-5-5"/><path d="M20 9H10a6 6 0 0 0 0 12h3"/>',
  copy: '<rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v1"/>',
  chevron: '<path d="m6 9 6 6 6-6"/>',
  x: '<path d="M18 6 6 18M6 6l12 12"/>',
  reset: '<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/>',
  up: '<path d="m18 15-6-6-6 6"/>', down: '<path d="m6 9 6 6 6-6"/>',
  trash: '<path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14"/>',
  dice: '<rect x="3" y="3" width="18" height="18" rx="3"/><circle cx="8.5" cy="8.5" r="1"/><circle cx="15.5" cy="15.5" r="1"/><circle cx="12" cy="12" r="1"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
  play: '<path d="M7 4v16l13-8z"/>',
  text: '<path d="M4 19 9 5l5 14M5.8 14h6.4M15 19l3-8 3 8M15.9 17h4.2"/>',
  help: '<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .8-1 1.5v.7M12 17h.01"/>',
  image: '<rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="9" cy="10" r="2"/><path d="m21 17-5-5-9 8"/>',
  grid: '<rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/>',
};
const icon = (name) => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${ICONS[name] || ""}</svg>`;
const SWATCHES = ["#3B7DD8", "#E8833A", "#2E9E6E", "#B04FC2", "#D4A72C", "#D0455B", "#20A3B4", "#8A6D3B", "#7A4FD6", "#59636E"];
const PIXELS = [2, 3, 4, 6, 10];

const S = {
  key: "", lang: "fr", T: {}, info: null, sheets: null, recipe: null, selection: { kind: "phase", index: 0 },
  level: localStorage.getItem("raylith.level") || "simple", past: [], future: [], stage: 0, pixel: 6, seed: 1,
  // Numbers of requests keep growing across reloads of the page: the server lets a newer one win, never an older one.
  job: Date.now() * 1000, shown: 0, map: null, mapSize: [0, 0], minerals: [], problems: [], yaml: "", tab: "yaml", busyTurn: false,
  pendingTurn: null, timer: 0, lost: false, shut: { },
};

// ---------- texts
const t = (key, values) => {
  let text = S.T[key] ?? key;
  for (const [k, v] of Object.entries(values || {})) text = text.replace(`{${k}}`, v);
  return text;
};
const mineralName = (name) => S.T[`mineral.${name}`] ?? name.replace(/_/g, " ");
const rockName = (name) => S.T[`rock.${name}`] ?? name;
const number = (value, digits = 2) => new Intl.NumberFormat(S.lang, { maximumFractionDigits: digits }).format(value);

async function language(lang) {
  S.lang = lang === "en" ? "en" : "fr";
  S.T = await (await fetch(`${S.lang}.json`)).json();
  localStorage.setItem("raylith.lang", S.lang);
  document.documentElement.lang = S.lang;
  $("#language").value = S.lang;
  $$("[data-t]").forEach((e) => { e.textContent = t(e.dataset.t); });
  if (S.info) { fillMinerals(); fillField(); drawAll(); fillRecents(); if (S.studio === "series") { drawSeriesLeft(); drawSeriesProps(); seriesChanged(); if (!S.seriesShown) seriesEmpty(); } }
}

// ---------- server
async function api(path, body) {
  const options = { headers: { "X-Raylith-Key": S.key } };
  if (body !== undefined) { options.method = "POST"; options.headers["Content-Type"] = "application/json"; options.body = JSON.stringify(body); }
  let answer;
  try { answer = await fetch(path, options); } catch (error) { lost(); throw error; }
  if (answer.status === 403 || answer.status === 421) { lost(); throw new Error("refused"); }
  return answer;
}
const json = async (path, body) => (await api(path, body)).json();
function lost() { S.lost = true; message(t("status.lost"), true); }

// ---------- recipe helpers
const clone = (value) => JSON.parse(JSON.stringify(value));
const sheet = (path) => S.sheets.keys[path];
function target(path) {
  if (path.startsWith("phases.")) return [S.recipe.phases[S.selection.index], path.slice(7).split(".")];
  return [S.recipe, path.split(".")];
}
function read(path) {
  let [where, parts] = target(path);
  for (const p of parts) { if (where == null || typeof where !== "object") return undefined; where = where[p]; }
  return where;
}
function write(path, value) {
  const [root, parts] = target(path);
  const chain = [root];
  let where = root;
  for (const p of parts.slice(0, -1)) { if (typeof where[p] !== "object" || where[p] === null) where[p] = {}; where = where[p]; chain.push(where); }
  const last = parts[parts.length - 1];
  if (value === undefined) delete where[last]; else where[last] = value;
  for (let i = chain.length - 1; i > 0; i--) {           // empty groups go away, as a person would write the file
    if (Object.keys(chain[i]).length === 0) delete chain[i - 1][parts[i - 1]]; else break;
  }
}
function composition(value) {
  if (typeof value === "string") { const m = value.match(/^[A-Za-z]+(\d+(?:\.\d+)?)$/); return m ? Number(m[1]) / 100 : undefined; }
  if (value && typeof value === "object") return composition(value.mean);
  return value;
}
function valueOf(path) {
  if (path === "phases.composition.mean") {
    const raw = read("phases.composition");
    return typeof raw === "object" && raw !== null ? composition(raw.mean) : composition(raw);
  }
  return read(path);
}
function setValue(path, value) {
  const s = sheet(path);
  if (path === "phases.composition.mean") {
    const raw = read("phases.composition");
    if (typeof raw !== "object" || raw === null) write("phases.composition", value === undefined ? undefined : { mean: value });
    else write("phases.composition.mean", value);
    return;
  }
  if (value !== undefined && "default" in s && value === s.default && !s.required) value = undefined;
  write(path, value);
}
function mineralInfo(name) { return S.info.minerals.find((m) => m.name === name); }
function shareOf(index) {
  const phases = S.recipe.phases;
  if (phases[index].fraction !== "rest") return Number(phases[index].fraction) || 0;
  return Math.max(0, 1 - phases.reduce((sum, p) => sum + (p.fraction === "rest" ? 0 : Number(p.fraction) || 0), 0));
}

// ---------- history
function remember() { S.past.push(JSON.stringify(S.recipe)); if (S.past.length > 200) S.past.shift(); S.future = []; tools(); }
function undo() { if (!S.past.length) return; S.future.push(JSON.stringify(S.recipe)); S.recipe = JSON.parse(S.past.pop()); changed(true); }
function redo() { if (!S.future.length) return; S.past.push(JSON.stringify(S.recipe)); S.recipe = JSON.parse(S.future.pop()); changed(true); }
function tools() { $("#undo").disabled = !S.past.length; $("#redo").disabled = !S.future.length; }

function load(recipe) {
  if (S.recipe) remember();
  S.recipe = clone(recipe);
  S.selection = { kind: "phase", index: Math.max(0, S.recipe.phases.findIndex((p) => p.mineral)) };
  changed(true);
}
function changed(redraw) {
  if (S.selection.kind === "phase" && S.selection.index >= S.recipe.phases.length) S.selection.index = S.recipe.phases.length - 1;
  localStorage.setItem("raylith.last", JSON.stringify(S.recipe));
  tools();
  if (redraw) drawAll(); else { drawLeft(); }
  schedule();
}

// ---------- drawing the panels
function drawAll() { drawLeft(); drawProps(); drawDrawer(); drawProblems(); }

// The same mineral twice: what its recipe says of its shape tells the two apart, then its habit, then its size.
function kindOf(phase) {
  const inside = phase.inside || {}, shape = phase.shape || {};
  if (inside.chambers && inside.chambers.turns) return t("kind.spiral");
  if (inside.chambers) return t("kind.chamber");
  if (shape.bow) return t("kind.plate");
  const habit = sheet("phases.habit").choices[phase.habit ?? "mosaic"];
  return habit ? habit[S.lang].toLowerCase() : String(phase.habit);
}
function drawLeft() {
  const parts = $("#rockparts");
  parts.replaceChildren();
  for (const name of ["rock", "mosaic", "damage", "foliation"]) {
    const row = make("div", "item");
    row.append(make("span", "nm", name === "rock" ? `${t("group.rock")} : ${rockName(S.recipe.name)}` : t(`group.${name}`)));
    if (S.lang === "en" && name === "rock") row.firstChild.textContent = `${t("group.rock")}: ${rockName(S.recipe.name)}`;
    if (S.selection.kind === "group" && S.selection.name === name) row.classList.add("on");
    if (S.problems.some((p) => (p.place || "").startsWith(name === "rock" ? "name" : name))) row.classList.add("bad");
    row.addEventListener("click", () => { S.selection = { kind: "group", name }; drawLeft(); drawProps(); });
    parts.append(row);
  }
  const list = $("#phases");
  list.replaceChildren();
  S.recipe.phases.forEach((phase, index) => {
    const row = make("div", "item");
    const swatch = make("span", "swatch"); swatch.style.background = SWATCHES[index % SWATCHES.length];
    const name = phase.mineral ? mineralName(phase.mineral) : rockName(typeof phase.rock === "string" ? phase.rock : (phase.rock && phase.rock.name) || "?");
    const share = shareOf(index);
    const bar = make("span", "bar"); const fill = make("span"); fill.style.width = `${Math.min(100, share * 100)}%`; bar.append(fill);
    const pct = make("span", "share" + (phase.fraction === "rest" ? " rest" : ""), `${number(share * 100, share < 0.01 ? 2 : 1)} %`);
    const label = make("span", "nm", name);
    // the same mineral twice: its habit tells the two apart (first grains with their own shape, then the filling)
    if (phase.mineral && S.recipe.phases.filter((p) => p.mineral === phase.mineral).length > 1) {
      const same = S.recipe.phases.filter((p) => p.mineral === phase.mineral && kindOf(p) === kindOf(phase));
      const size = same.length > 1 && phase.size_um ? ` · ${number(phase.size_um, 0)} µm` : "";
      label.append(make("small", "habit", ` · ${kindOf(phase)}${size}`));
    }
    row.append(swatch, label, bar, pct);
    if (S.selection.kind === "phase" && S.selection.index === index) row.classList.add("on");
    if (S.problems.some((p) => (p.place || "").startsWith(`phases[${index}]`))) row.classList.add("bad");
    row.addEventListener("click", () => { S.selection = { kind: "phase", index }; drawLeft(); drawProps(); });
    list.append(row);
  });
  const sum = S.recipe.phases.reduce((s, p) => s + (p.fraction === "rest" ? 0 : Number(p.fraction) || 0), 0);
  const hasRest = S.recipe.phases.some((p) => p.fraction === "rest");
  const box = $("#sum");
  box.textContent = `${t("left.sum")} : ${number(hasRest ? 100 : sum * 100, 1)} %`;
  if (S.lang === "en") box.textContent = `${t("left.sum")}: ${number(hasRest ? 100 : sum * 100, 1)} %`;
  box.classList.toggle("bad", hasRest ? sum > 1.000001 : Math.abs(sum - 1) > 1e-6);
}

function fillMinerals() {
  const select = $("#addmineral");
  select.replaceChildren(new Option(`+ ${t("left.add")}`, ""));
  [...S.info.minerals].sort((a, b) => mineralName(a.name).localeCompare(mineralName(b.name), S.lang))
    .forEach((m) => select.append(new Option(mineralName(m.name), m.name)));
}

function keysFor(selection) {
  const all = Object.keys(S.sheets.keys);
  if (selection.kind === "group") return all.filter((k) => (selection.name === "rock" ? k === "name" : k.startsWith(selection.name + ".")));
  return all.filter((k) => k.startsWith("phases."));
}

// A sheet that only makes sense beside other keys waits for them: the size of the small crystals, once there are some.
function hasNeeds(s) {
  return Object.entries(s.needs || {}).every(([path, usual]) => {
    const value = read(path);
    return typeof usual === "string" ? value === usual : typeof value === "number" && value > 0;
  });
}

function drawProps() {
  const props = $("#props");
  props.replaceChildren();
  const sel = S.selection;
  if (sel.kind === "phase" && !S.recipe.phases[sel.index]) { props.append(make("div", "empty", t("right.none"))); return; }
  const phase = sel.kind === "phase" ? S.recipe.phases[sel.index] : null;
  $("#righttitle").textContent = phase ? (phase.mineral ? mineralName(phase.mineral) : rockName(String(phase.rock && (phase.rock.name || phase.rock)))) : t(`group.${sel.name}`);
  if (phase) {
    const actions = make("div", "actions");
    const move = (step) => { const i = sel.index, j = i + step; const list = S.recipe.phases; if (j < 0 || j >= list.length) return;
      remember(); [list[i], list[j]] = [list[j], list[i]]; S.selection.index = j; changed(true); };
    actions.append(button("up", "right.up", () => move(-1)), button("down", "right.down", () => move(1)), make("span", "grow"),
      button("trash", "right.remove", () => { if (S.recipe.phases.length < 2) return; remember(); S.recipe.phases.splice(sel.index, 1); changed(true); }));
    props.append(actions);
  }
  if (phase && !phase.mineral) { props.append(make("div", "empty", t("right.none"))); return; }
  const groups = new Map();
  let hidden = 0;
  for (const path of keysFor(sel)) {
    const s = sheet(path);
    if (s.level === "complete" && S.level === "simple") { hidden++; continue; }
    if (s.only === "solid_solution" && !(mineralInfo(phase.mineral) || {}).solid_solution) continue;
    if (s.only === "varieties" && !((mineralInfo(phase.mineral) || {}).varieties || []).length) continue;
    if (!hasNeeds(s)) continue;
    const parts = path.split(".");
    const group = s.group ? s.group : phase ? (parts.length === 2 ? "phases" : parts[1]) : parts[0] === "name" ? "rock" : parts[0];
    if (!groups.has(group)) groups.set(group, []);
    groups.get(group).push(path);
  }
  for (const [group, paths] of groups) {
    const section = make("div", "section" + (S.shut[group] ? " shut" : ""));
    const title = make("div", "stitle"); title.innerHTML = icon("chevron"); title.append(S.sheets.groups[group][S.lang]);
    title.addEventListener("click", () => { S.shut[group] = !S.shut[group]; section.classList.toggle("shut"); });
    const rows = make("div", "rows");
    for (const path of paths) rows.append(...property(path, phase));
    section.append(title, rows);
    props.append(section);
  }
  if (hidden) props.append(make("div", "note", t("right.hidden")));
  const extra = phase ? extraPaths(phase, "phases.") : sel.name === "rock" ? ["settings", "minerals"].filter((k) => S.recipe[k] && Object.keys(S.recipe[k]).length)
    : extraPaths(S.recipe[sel.name] || {}, `${sel.name}.`);
  if (extra.length) {
    const note = make("div", "yamlonly");
    const [before, after] = t("right.yamlonly").split("{k}");
    note.append(before, make("code", null, extra.map((k) => k.replace(/^phases\./, "")).join(", ")), after || "");
    props.append(note);
  }
}

// Keys of the recipe that no sheet covers yet: they stay as they are, and the page says so.
function extraPaths(object, prefix) {
  const out = [];
  const known = Object.keys(S.sheets.keys);
  for (const [key, value] of Object.entries(object)) {
    const path = prefix + key;
    if (known.includes(path) || value === null || value === undefined) continue;
    if (value && typeof value === "object" && !Array.isArray(value) && known.some((k) => k.startsWith(path + "."))) out.push(...extraPaths(value, path + "."));
    else if (!(path === "phases.composition" && typeof value !== "object")) out.push(path);
  }
  return out;
}

function button(name, tip, action) {
  const b = make("button", "tool icon"); b.innerHTML = icon(name); b.dataset.tip = tip; b.addEventListener("click", action); return b;
}

function property(path, phase) {
  const s = sheet(path);
  const row = make("div", "prop");
  const label = make("label", null, (s.short || s.label)[S.lang]);
  label.addEventListener("mouseenter", (e) => tipSheet(e, path));
  label.addEventListener("mouseleave", hideTip);
  const control = make("div", "ctl");
  const value = valueOf(path);
  const modified = value !== undefined && !("default" in s && value === s.default) && !s.required && path !== "phases.mineral" && path !== "name";
  row.classList.toggle("modified", modified);
  const bad = S.problems.some((p) => placeKey(p.place) === path && (!phase || placeIndex(p.place) === S.selection.index));
  const out = [row];
  const habit = phase ? phase.habit ?? "mosaic" : null;
  if (path === "phases.size_um" && habit === "mosaic") {
    control.append(make("span", "caption", t("right.notused")));
  } else if (s.control === "slider") {
    control.append(numeric(path, value, bad));
  } else if (s.control === "fraction") {
    const rest = phase.fraction === "rest";
    const field = numeric(path, rest ? shareOf(S.selection.index) : value, bad, rest);
    const box = make("label", "check"); const tick = make("input"); tick.type = "checkbox"; tick.checked = rest;
    tick.addEventListener("change", () => {
      remember();
      if (tick.checked) { S.recipe.phases.forEach((p) => { if (p.fraction === "rest") p.fraction = Number(shareOf(S.recipe.phases.indexOf(p)).toFixed(4)); }); phase.fraction = "rest"; }
      else phase.fraction = Number(shareOf(S.selection.index).toFixed(4));
      changed(true);
    });
    box.append(tick, t("left.rest"));
    control.append(field, box);
  } else if (s.control === "list") {
    const select = make("select");
    const own = s.only === "varieties" ? ["none", ...mineralInfo(phase.mineral).varieties] : Object.keys(s.choices);
    for (const [word, names] of Object.entries(s.choices).filter(([word]) => own.includes(word))) select.append(new Option(names[S.lang], word));
    select.value = value ?? s.default ?? "none";
    select.addEventListener("change", () => { remember(); setValue(path, select.value === "none" ? undefined : select.value); changed(true); });
    control.append(select);
  } else if (s.control === "mineral") {
    const select = make("select");
    [...S.info.minerals].sort((a, b) => mineralName(a.name).localeCompare(mineralName(b.name), S.lang))
      .forEach((m) => select.append(new Option(mineralName(m.name), m.name)));
    if (value && !mineralInfo(value)) select.append(new Option(mineralName(value), value));
    select.value = value ?? s.absent;
    select.addEventListener("change", () => { remember(); write(path, select.value); if (path === "phases.mineral") { delete phase.composition; if (phase.color) delete phase.color.variety; } changed(true); });
    control.append(select);
  } else if (s.control === "text") {
    const input = make("input"); input.type = "text"; input.value = value ?? ""; input.spellcheck = false;
    input.addEventListener("change", () => { remember(); write(path, input.value.trim() || "rock"); changed(true); });
    control.append(input);
  }
  const reset = make("button", "reset" + (modified ? "" : " off")); reset.innerHTML = icon("reset"); reset.dataset.tip = "right.reset";
  reset.addEventListener("click", () => { remember(); setValue(path, undefined); changed(true); });
  row.append(label, control, reset);
  return out;
}

function placeKey(place) {
  if (!place) return "";
  const m = place.match(/^phases\[\d+\]\.?(.*)$/);
  if (m) return m[1] ? `phases.${m[1].replace(/\[\d+\]/g, "")}` : "phases.fraction";
  return place;
}
function placeIndex(place) { const m = (place || "").match(/^phases\[(\d+)\]/); return m ? Number(m[1]) : -1; }

// A number set by dragging sideways (Shift: finer) or typed after a click; the fill shows where it sits between the ends.
function numeric(path, value, bad, locked, bind) {
  const s = bind ? bind.sheet : sheet(path);
  const percent = s.unit === "%";
  const box = make("div", "num" + (bad ? " bad" : ""));
  box.tabIndex = 0;
  const fill = make("span", "fill"), val = make("span", "val"), unit = make("span", "unit", s.unit && !percent ? s.unit : percent ? "%" : "");
  box.append(fill, val, unit);
  const plain = !s.unit && s.min === 0 && s.step < 1 && s.scale !== "log";
  const usual = value === undefined || value === null;
  const start = usual ? (!bind && path === "phases.composition.mean" ? (mineralInfo(S.recipe.phases[S.selection.index].mineral) || {}).usual : undefined) ?? s.default ?? s.absent ?? (s.scale === "log" ? Math.sqrt(s.min * s.max) : (s.min + s.max) / 2) : Number(value);
  const show = (v, isUsual) => {
    const shown = percent ? v * 100 : v;
    const digits = Math.max(0, -Math.floor(Math.log10((percent ? s.step * 100 : s.step) || 1)));
    val.textContent = isUsual && s.auto ? t("right.usual") : number(shown, Math.min(4, digits));
    if (isUsual && s.auto) unit.textContent = "";
    const where = s.scale === "log" ? Math.log(Math.max(v, s.min) / s.min) / Math.log(s.max / s.min) : (v - s.min) / (s.max - s.min);
    fill.style.width = `${Math.max(0, Math.min(1, where)) * 100}%`;
    // A number with no unit gets a plain word too, beside it: the number stays.
    if (plain && !(isUsual && s.auto)) { unit.textContent = t(where <= 0 ? "word.none" : where <= 0.34 ? "word.little" : where <= 0.67 ? "word.medium" : "word.lot"); unit.classList.add("word"); }
  };
  box.classList.toggle("usual", usual && !!s.auto);
  show(start, usual);
  if (usual && s.auto) box.dataset.tip = "right.usual.tip";
  if (locked) { box.style.cursor = "default"; box.style.opacity = "0.75"; return box; }
  const snap = (v) => { v = Math.min(s.max, Math.max(s.min, v)); return Number((Math.round(v / s.step) * s.step).toFixed(6)); };
  let from = null, moved = false, current = start;
  box.addEventListener("pointerdown", (e) => { from = { x: e.clientX, v: current }; moved = false; box.setPointerCapture(e.pointerId); });
  box.addEventListener("pointermove", (e) => {
    if (!from) return;
    const dx = e.clientX - from.x;
    if (!moved && Math.abs(dx) < 3) return;
    if (!moved && !bind) remember();
    moved = true;
    const fine = e.shiftKey ? 0.1 : 1, width = 220;
    current = s.scale === "log" ? snap(from.v * Math.exp((dx / width) * fine * Math.log(s.max / s.min)))
      : snap(from.v + (dx / width) * fine * (s.max - s.min));
    box.classList.remove("usual"); unit.textContent = percent ? "%" : s.unit || "";
    show(current, false);
    if (bind) bind.set(current); else { setValue(path, current); changed(false); }
  });
  box.addEventListener("pointerup", () => {
    if (from && !moved) edit(); else if (moved) (bind ? bind.done() : drawProps());
    from = null;
  });
  box.addEventListener("keydown", (e) => { if (e.key === "Enter") edit(); });
  function edit() {
    const input = make("input"); input.type = "text";
    input.value = number(percent ? current * 100 : current, 6).replace(/\s/g, "");
    box.append(input); input.focus(); input.select();
    let done = false;
    const finish = (keep) => {
      if (done) return; done = true;
      const typed = Number(input.value.replace(",", ".").replace(/[^\d.eE+-]/g, ""));
      input.remove();
      if (keep && input.value.trim() !== "" && Number.isFinite(typed)) {
        const v = snap(percent ? typed / 100 : typed);
        if (bind) { bind.set(v); bind.done(); } else { remember(); setValue(path, v); changed(true); }
      }
    };
    input.addEventListener("keydown", (e) => { if (e.key === "Enter") finish(true); if (e.key === "Escape") finish(false); e.stopPropagation(); });
    input.addEventListener("blur", () => finish(true));
  }
  return box;
}

// ---------- tooltips
let tipTimer = 0;
function tipText(e, html) {
  clearTimeout(tipTimer);
  tipTimer = setTimeout(() => {
    const tip = $("#tooltip"); tip.replaceChildren(...html); tip.classList.remove("hidden");
    const r = e.target.getBoundingClientRect();
    const x = Math.min(window.innerWidth - tip.offsetWidth - 8, r.left), y = r.bottom + 6 + tip.offsetHeight > window.innerHeight ? r.top - tip.offsetHeight - 6 : r.bottom + 6;
    tip.style.left = `${Math.max(8, x)}px`; tip.style.top = `${y}px`;
  }, 350);
}
function tipSheet(e, path) {
  const s = sheet(path);
  const parts = [make("b", null, s.label[S.lang]), make("div", null, s.about[S.lang]), make("div", "ex", s.example),
    make("div", "kw", `${t("right.key")} : ${path.replace(/^phases\./, "")}`)];
  if (S.lang === "en") parts[3].textContent = `${t("right.key")}: ${path.replace(/^phases\./, "")}`;
  tipText(e, parts);
}
function hideTip() { clearTimeout(tipTimer); $("#tooltip").classList.add("hidden"); }
document.addEventListener("mouseover", (e) => { const el = e.target.closest("[data-tip]"); if (el) tipText({ target: el }, [make("div", null, t(el.dataset.tip))]); });
document.addEventListener("mouseout", (e) => { if (e.target.closest("[data-tip]")) hideTip(); });

// ---------- drawer
function drawDrawer() {
  if (S.studio === "series") {
    $("#yaml").textContent = S.tab === "yaml" ? S.seriesYaml : `# ${t("series.command.about")}\nraylith run ${S.run.name}/simulation.yml --out ${S.run.name}`;
    $$(".tab").forEach((b) => b.classList.toggle("on", b.dataset.tab === S.tab));
    return;
  }
  const name = S.recipe.name || "rock";
  $("#yaml").textContent = S.tab === "yaml" ? S.yaml : `# ${t("drawer.command.about")}\nraylith check ${name}.yml\nraylith render ${name}.yml --out images`;
  $$(".tab").forEach((b) => b.classList.toggle("on", b.dataset.tab === S.tab));
}

// ---------- problems told in the language of the page
function problemText(p) {
  const r = p.reason || "";
  let m;
  if ((m = r.match(/add up to ([\d.]+)/))) return t("problem.sum", { g: `${number(Number(m[1]) * 100, 1)} %` });
  if (/habit 'mosaic'|fill the space/.test(r)) return t("problem.mosaic");
  if (/mosaic is missing/.test(r) || p.place === "mosaic") return t("problem.mosaic_size");
  if (/unknown mineral/.test(r)) return t("problem.mineral");
  if (/'rest'/.test(r)) return t("problem.rest");
  if (/more than|at least|positive/.test(r)) return t("problem.more");
  if (/less than|at most/.test(r)) return t("problem.less");
  return t("problem.other");
}
function placeText(place) {
  if (!place) return "";
  const key = placeKey(place), i = placeIndex(place);
  const s = S.sheets.keys[key];
  const what = s ? s.label[S.lang] : key.replace(/^phases\./, "");
  if (i >= 0) { const p = S.recipe.phases[i]; return `${p && p.mineral ? mineralName(p.mineral) : `#${i + 1}`} · ${what}`; }
  return what;
}
function drawProblems() {
  const box = $("#problems");
  box.replaceChildren();
  box.classList.toggle("hidden", !S.problems.length);
  if (!S.problems.length) return;
  box.append(make("b", null, t("problem.title")));
  for (const p of S.problems) {
    const row = make("div", null, problemText(p));
    if (p.place) { const where = make("div", "where", t("problem.where", { p: placeText(p.place) })); row.append(where); }
    box.append(row);
  }
}

// ---------- the slides
function frameSize() {
  const frame = $(".frame");
  const ratio = Math.min(window.devicePixelRatio || 1, 1.5);
  let w = Math.floor(frame.clientWidth * ratio), h = Math.floor(frame.clientHeight * ratio);
  w = Math.max(64, Math.min(w, 1200)); h = Math.max(48, Math.min(h, 900));
  while (w * h > 900000) { w = Math.floor(w * 0.9); h = Math.floor(h * 0.9); }
  return [w, h];
}
function fillField() {
  const select = $("#field"); const [w] = frameSize(); select.replaceChildren();
  for (const px of PIXELS) select.append(new Option(`${number((w * px) / 1000, 1)} mm`, String(px)));
  select.value = String(S.pixel);
}
function schedule() {
  clearTimeout(S.timer);
  S.timer = setTimeout(() => cut("preview"), 140);
  json("/api/yaml", { recipe: S.recipe }).then((r) => { if (r.yaml) { S.yaml = r.yaml; drawDrawer(); } }).catch(() => {});
}
function waiting(on) { $$(".frame .wait").forEach((w) => w.classList.toggle("hidden", !on)); }
// A coarse preview first, then the working image: one ray per pixel, to set the rock quickly. Full quality is for saving.
async function cut(quality) {
  const job = ++S.job;
  const work = quality === "work";
  const [w, h] = frameSize();
  const scale = work ? 1 : 3;
  const body = { job, recipe: S.recipe, width: Math.max(16, Math.round(w / scale)), height: Math.max(16, Math.round(h / scale)),
    pixel_um: S.pixel * scale, seed: S.seed, stage_deg: S.stage, quality };
  if (work) S.lastCut = { width: body.width, height: body.height, pixel_um: body.pixel_um, seed: body.seed };
  message(t(work ? "status.fine" : "status.preview")); progress(true, quality);
  if (!$("#ppl").getAttribute("src")) waiting(true);
  let result;
  try { result = await json("/api/render", body); } catch { return; }
  if (result.stale || job < S.shown) return;
  if (result.refused) { message(result.refused, true); progress(false); return; }
  S.problems = result.problems || [];
  if (S.problems.length) {
    progress(false); drawLeft(); drawProps(); drawProblems();
    message(t("status.problems", { n: S.problems.length }), true);
    try { S.yaml = (await json("/api/yaml", { recipe: S.recipe })).yaml; } catch { /* the server said why already */ }
    drawDrawer();
    return;
  }
  S.shown = job; S.quality = quality;
  waiting(false);
  for (const mode of ["ppl", "xpl"]) { const img = $(`#${mode}`); img.src = result[mode]; img.classList.toggle("coarse", !work); }
  S.map = Uint8Array.from(atob(result.map), (c) => c.charCodeAt(0)); S.mapSize = [result.width, result.height]; S.minerals = result.minerals;
  S.yaml = result.yaml; drawDrawer(); drawProblems(); drawLeft();
  const tag = $("#previewtag"); tag.classList.remove("hidden"); tag.textContent = t(work ? "view.work" : "view.preview");
  tag.dataset.tip = "view.work.tip"; tag.classList.toggle("work", work);
  if (!work) { message(t("status.previewed")); if (job === S.job) cut("work"); }
  else { message(t("status.done", { s: number(result.seconds, 1) })); progress(false); }
}
// While the stage is dragged, the preview turns, which is quick; once let go, the working image turns.
async function turn(quality) {
  if (S.busyTurn) { S.pendingTurn = [S.stage, quality]; return; }
  S.busyTurn = true;
  if (quality === "work") progress(true, "work");
  try {
    const result = await json("/api/turn", { stage_deg: S.stage, quality });
    if (result.ppl) {
      for (const mode of ["ppl", "xpl"]) { const img = $(`#${mode}`); img.src = result[mode]; img.classList.toggle("coarse", quality !== "work"); }
      const tag = $("#previewtag"); tag.textContent = t(quality === "work" ? "view.work" : "view.preview");
    }
  } catch { /* told already */ }
  if (quality === "work") { progress(false); message(t("status.ready")); }
  S.busyTurn = false;
  const next = S.pendingTurn; S.pendingTurn = null;
  if (next && (next[0] !== S.stage || next[1] !== quality)) turn(next[1]);
}
function setStage(deg, quality = "work") {
  S.stage = ((Math.round(deg) % 360) + 360) % 360;
  $("#stage").value = String(S.stage % 181); $("#stagevalue").textContent = `${S.stage}°`;
  turn(quality);
}
function message(text, bad) { const m = $("#message"); m.textContent = text; m.classList.toggle("bad", !!bad); }
let poll = 0;
// What the engine is doing, as it counts it: never a made-up animation. The time left shows only once it is measured.
function stepWords(step) { return S.T[`step.${step}`] ? t(`step.${step}`) : t("step.other"); }
function leftWords(left) {
  if (left == null) return "";
  if (left < 1.5) return t("step.soon");
  return left < 90 ? t("step.seconds", { s: Math.round(left) }) : t("step.minutes", { m: Math.round(left / 60) });
}
function showWork(p, kind) {
  const band = $("#working"); band.classList.remove("hidden");
  kind = p.quality || kind;
  $("#workkind").textContent = kind ? t(kind === "work" ? "step.work" : kind === "full" ? "step.full" : "step.preview") : "";
  $("#workstep").textContent = stepWords(p.step);
  const known = p.total > 0, bar = $("#workbar");
  bar.classList.toggle("unknown", !known);
  const share = known ? Math.min(1, p.done / p.total) : 0;
  bar.firstChild.style.width = `${100 * share}%`;
  $("#progress").firstChild.style.width = `${100 * share}%`;
  $("#workleft").textContent = known && p.left == null ? t("step.percent", { p: Math.round(100 * share) }) : leftWords(p.left);
  message(`${stepWords(p.step)}${known ? ` · ${t("step.percent", { p: Math.round(100 * share) })}` : ""}`);
}
function progress(on, kind) {
  const bar = $("#progress"); bar.classList.toggle("hidden", !on); clearInterval(poll);
  if (!on) { $("#working").classList.add("hidden"); return; }
  bar.firstChild.style.width = "0%";
  // A new calculation starts from nothing: the band says so at once, before the engine is first asked.
  if (!$("#working").classList.contains("hidden")) {
    $("#workkind").textContent = t(kind === "work" ? "step.work" : kind === "full" ? "step.full" : "step.preview");
    $("#workbar").firstChild.style.width = "0%"; $("#workleft").textContent = "";
  }
  const mine = setInterval(async () => {
    try { const p = await json("/api/progress"); if (p.step && poll === mine) showWork(p, kind); } catch { clearInterval(mine); }
  }, 200);
  poll = mine;
}
function hover(e) {
  const img = e.currentTarget.querySelector("img");
  const label = e.currentTarget.querySelector(".hover");
  if (!S.map || !img.naturalWidth) return;
  // The image fills its frame and keeps its shape: find where it is drawn inside.
  const box = img.getBoundingClientRect(), fit = Math.min(box.width / img.naturalWidth, box.height / img.naturalHeight);
  const r = { width: img.naturalWidth * fit, height: img.naturalHeight * fit };
  r.left = box.left + (box.width - r.width) / 2; r.top = box.top + (box.height - r.height) / 2;
  const x = Math.floor(((e.clientX - r.left) / r.width) * S.mapSize[0]), y = Math.floor(((e.clientY - r.top) / r.height) * S.mapSize[1]);
  if (x < 0 || y < 0 || x >= S.mapSize[0] || y >= S.mapSize[1]) { label.classList.add("hidden"); return; }
  const name = mineralName(S.minerals[S.map[y * S.mapSize[0] + x]] || "");
  label.textContent = name; label.classList.remove("hidden");
  $("#hoverline").textContent = t("status.hover", { m: name });
}

// ---------- welcome, gallery, open and save
const GENERAL = (lang) => ({ version: 1, name: lang === "fr" ? "ma_roche" : "my_rock", mosaic: { size_um: 600 },
  phases: [{ mineral: "biotite", fraction: 0.06, habit: "crystal", size_um: 400 },
    { mineral: "plagioclase", fraction: 0.3, habit: "anhedral", size_um: 800 }, { mineral: "orthoclase", fraction: 0.25 },
    { mineral: "quartz", fraction: "rest" }] });

function showWelcome() {
  $("#welcome").classList.remove("hidden");
  $("#w-resume").disabled = !localStorage.getItem("raylith.last");
  fillRecents();
  setTimeout(() => $("#m-general").focus(), 0);
}
const closeVeil = (id) => {
  $(id).classList.add("hidden");
  if (id !== "#savebox") setTimeout(firstTour, 500);
};
// The first tour waits until nothing covers the screen: the gallery often follows the welcome window.
function firstTour() {
  if (!localStorage.getItem("raylith.tour") && !$(".veil:not(.hidden)") && $("#tour").classList.contains("hidden")) tour(0);
}
async function thumbInto(img, name, own) {
  try { const answer = await api(`/api/thumb?name=${encodeURIComponent(name)}${own ? "&own=1" : ""}`); if (answer.ok) img.src = URL.createObjectURL(await answer.blob()); } catch { /* no image */ }
}
function fillRecents() {
  const box = $("#recents"); box.replaceChildren();
  const recents = (S.info && S.info.recents) || [];
  if (!recents.length) { box.append(make("p", "caption", t("welcome.none"))); return; }
  for (const r of recents.slice(0, 5)) {
    const row = make("button", "recentrow");
    const img = make("img", "thumb"); img.alt = "";
    if (r.thumb) thumbInto(img, r.name, true);
    const text = make("span"); text.append(make("b", null, r.name), make("span", "caption", new Date(r.saved * 1000).toLocaleString(S.lang, { dateStyle: "medium", timeStyle: "short" })));
    row.append(img, text);
    row.addEventListener("click", () => openRock(r.name));
    box.append(row);
  }
}
async function openRock(name) {
  const answer = await json(`/api/rock?name=${encodeURIComponent(name)}`);
  if (answer.recipe) { load(answer.recipe); closeVeil("#welcome"); closeVeil("#gallery"); }
}
let family = "plutonic";
function showGallery() {
  closeVeil("#welcome");
  $("#gallery").classList.remove("hidden");
  const families = [...new Set(S.info.gallery.map((r) => r.family))];
  const bar = $("#families"); bar.replaceChildren();
  for (const f of families) {
    const b = make("button", f === family ? "on" : "", t(`family.${f}`));
    b.addEventListener("click", () => { family = f; showGallery(); });
    bar.append(b);
  }
  const cards = $("#cards"); cards.replaceChildren();
  for (const rock of S.info.gallery.filter((r) => r.family === family)) {
    const card = make("button", "card"); const img = make("img"); img.alt = "";
    card.append(img, make("b", null, rockName(rock.name)));
    card.addEventListener("click", () => openRock(rock.name));
    cards.append(card);
    thumbInto(img, rock.name, false);
  }
}
function showSave() {
  $("#savebox").classList.remove("hidden");
  $("#savefolder").textContent = S.info.folder;
  $("#saveerror").classList.add("hidden");
  const input = $("#savename"); input.value = (S.recipe.name || "rock").replace(/[^A-Za-z0-9_-]/g, "_").slice(0, 64); input.focus(); input.select();
}
async function save() {
  const name = $("#savename").value.trim(), error = $("#saveerror");
  if (!/^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$/.test(name)) { error.textContent = t("save.bad"); error.classList.remove("hidden"); return; }
  message(t("status.saving")); progress(true, "full");
  const answer = await api("/api/save", { name, recipe: S.recipe, language: S.lang, stage_deg: S.stage, ...(S.lastCut || {}) });
  const result = await answer.json();
  progress(false);
  if (answer.status === 409) { error.textContent = t("save.taken"); error.classList.remove("hidden"); return; }
  if (result.problems) { S.problems = result.problems; drawAll(); closeVeil("#savebox"); return; }
  if (!answer.ok) { error.textContent = t("save.bad"); error.classList.remove("hidden"); return; }
  closeVeil("#savebox");
  message(t("status.saved", { f: result.folder, n: result.written.join(", ") }));
  S.info.recents = (await json("/api/info")).recents;
}
async function saveImage() {
  if (!S.lastCut) return;
  message(t("status.imagesaving")); progress(true, "full");
  let result;
  try { result = await json("/api/image", { name: S.recipe.name, recipe: S.recipe, language: S.lang, stage_deg: S.stage, ...S.lastCut }); }
  catch { progress(false); return; }
  progress(false);
  if (result.problems) { S.problems = result.problems; drawAll(); return; }
  message(t("status.imagesaved", { f: result.folder, n: result.written.join(", ") }));
}
// ---------- guided tour, at the first opening, and again from the help button
const TOUR = ["#left", "#views", "#right", "#saveimage"];
function tour(step = 0) {
  $$(".touring").forEach((e) => e.classList.remove("touring"));
  const box = $("#tour");
  if (step >= TOUR.length || S.studio !== "rock") { box.classList.add("hidden"); localStorage.setItem("raylith.tour", "seen"); return; }
  const target = $(TOUR[step]); target.classList.add("touring");
  $("#tourtitle").textContent = t(`tour.${step + 1}.title`); $("#tourtext").textContent = t(`tour.${step + 1}.text`);
  $("#tourcount").textContent = t("tour.count", { i: step + 1, n: TOUR.length });
  $("#tournext").textContent = t(step === TOUR.length - 1 ? "tour.end" : "tour.next");
  $("#tournext").onclick = () => tour(step + 1);
  box.classList.remove("hidden");
  const r = target.getBoundingClientRect(), w = box.offsetWidth, h = box.offsetHeight;
  let x = r.right + 12, y = r.top + 40;
  if (x + w > innerWidth - 8) x = r.left - w - 12;
  if (x < 8) { x = Math.min(innerWidth - w - 8, Math.max(8, r.left + (r.width - w) / 2)); y = r.bottom + 10; }
  if (y + h > innerHeight - 8) y = Math.max(8, innerHeight - h - 8);
  box.style.left = `${x}px`; box.style.top = `${y}px`;
}
function bigText(on) { document.documentElement.dataset.size = on ? "large" : ""; localStorage.setItem("raylith.size", on ? "large" : ""); $("#big").classList.toggle("on", on); }
async function openFile(file) {
  const text = await file.text();
  const result = await json("/api/parse", { text });
  if (result.recipe) { load(result.recipe); closeVeil("#welcome"); }
  else { S.problems = result.problems || []; drawProblems(); message(t("status.problems", { n: S.problems.length }), true); closeVeil("#welcome"); }
}


// ---------- Series: many sections at once, written as a simulation file, computed in the folder of the studio
S.studio = "rock";
S.run = { name: "", rocks: new Set(["granite", "basalt", "quartzite", "sandstone"]), current: false, count: 1, vary: 0.2, seed: 0,
  "cut.width": 1000, "cut.height": 1000, "cut.pixel_um": 2.0, "views.ppl": true, "views.xpl": "0,15,30,45,60,75,90",
  "output.image": "jpg", "output.mineral_map": true, "output.stats": false };
S.seriesYaml = ""; S.seriesShown = 0; S.seriesPoll = 0;

function simulation() {
  const r = S.run;
  const rocks = [...(r.current ? [S.recipe] : []), ...S.info.gallery.map((g) => g.name).filter((n) => r.rocks.has(n))];
  const views = [];
  if (r["views.ppl"]) views.push({ mode: "ppl" });
  if (r["views.xpl"] !== "none") views.push({ mode: "xpl", stage_deg: r["views.xpl"].split(",").map(Number) });
  return { version: 1, rocks, count: Math.max(1, r.count * rocks.length), seed: r.seed, vary: r.vary,
    cut: { width: r["cut.width"], height: r["cut.height"], pixel_um: r["cut.pixel_um"] }, views: views.length ? views : [{ mode: "ppl" }],
    output: { image: r["output.image"], maps: r["output.mineral_map"] ? ["mineral"] : [], stats: r["output.stats"] } };
}
function seriesChanged() {
  const n = (S.run.current ? 1 : 0) + S.run.rocks.size;
  $("#seriescount").textContent = t("series.total", { n: S.run.count * n });
  clearTimeout(S.seriesTimer);
  S.seriesTimer = setTimeout(async () => {
    if (!n) { S.seriesYaml = ""; drawDrawer(); return; }
    try {
      const answer = await json("/api/series/yaml", { name: S.run.name, simulation: simulation() });
      S.seriesYaml = answer.yaml || ""; seriesProblems(answer.problems || []); drawDrawer();
    } catch { /* told already */ }
  }, 200);
}
function seriesProblems(list) {
  const box = $("#seriesproblems"); box.replaceChildren(); box.classList.toggle("hidden", !list.length);
  if (!list.length) return;
  box.append(make("b", null, t("problem.title")));
  for (const p of list) { const row = make("div", null, problemText(p)); if (p.place) row.append(make("div", "where", t("problem.where", { p: ((S.sheets.series[p.place] || {}).label || {})[S.lang] || p.place }))); box.append(row); }
}
function drawSeriesLeft() {
  const list = $("#seriesrocks"); list.replaceChildren();
  const tick = (label, on, change) => {
    const row = make("div", "item"); const box = make("label", "check"); const input = make("input"); input.type = "checkbox"; input.checked = on;
    input.addEventListener("change", () => { change(input.checked); seriesChanged(); });
    box.append(input, make("span", null, label)); row.append(box); return row;
  };
  list.append(tick(`${t("series.current")} : ${rockName(S.recipe.name)}`.replace(" :", S.lang === "fr" ? " :" : ":"), S.run.current, (v) => { S.run.current = v; }));
  let family = "";
  for (const rock of S.info.gallery) {
    if (rock.family !== family) { family = rock.family; list.append(make("div", "family", t(`family.${family}`))); }
    list.append(tick(rockName(rock.name), S.run.rocks.has(rock.name), (v) => { if (v) S.run.rocks.add(rock.name); else S.run.rocks.delete(rock.name); }));
  }
}
function drawSeriesProps() {
  const props = $("#seriesprops"); props.replaceChildren();
  const naming = make("div", "prop"); const label = make("label", null, t("series.name")); const input = make("input"); input.type = "text";
  input.value = S.run.name; input.maxLength = 64; input.spellcheck = false;
  input.addEventListener("change", () => { const v = input.value.trim().replace(/[^A-Za-z0-9_-]/g, "_").slice(0, 64); S.run.name = /^[A-Za-z0-9]/.test(v) ? v : S.run.name; input.value = S.run.name; seriesChanged(); });
  const ctl = make("div", "ctl"); ctl.append(input); naming.append(label, ctl, make("span", "reset off")); props.append(naming);
  const groups = new Map();
  for (const [path, s] of Object.entries(S.sheets.series)) {
    if (s.level === "complete" && S.level === "simple") continue;
    const group = path.includes(".") ? path.split(".")[0] : "series";
    if (!groups.has(group)) groups.set(group, []);
    groups.get(group).push(path);
  }
  for (const [group, paths] of groups) {
    const section = make("div", "section"); const title = make("div", "stitle"); title.innerHTML = icon("chevron"); title.append(S.sheets.groups[group][S.lang]);
    title.addEventListener("click", () => section.classList.toggle("shut"));
    const rows = make("div", "rows");
    for (const path of paths) {
      const s = S.sheets.series[path]; const row = make("div", "prop"); const name = make("label", null, (s.short || s.label)[S.lang]);
      name.addEventListener("mouseenter", (e) => tipText(e, [make("b", null, s.label[S.lang]), make("div", null, s.about[S.lang]), make("div", "ex", s.example)]));
      name.addEventListener("mouseleave", hideTip);
      const control = make("div", "ctl");
      if (s.control === "slider") control.append(numeric(path, S.run[path], false, false, { sheet: s, set: (v) => { S.run[path] = v; seriesChanged(); }, done: drawSeriesProps }));
      else if (s.control === "check") { const box = make("label", "check"); const input2 = make("input"); input2.type = "checkbox"; input2.checked = !!S.run[path];
        input2.addEventListener("change", () => { S.run[path] = input2.checked; seriesChanged(); }); box.append(input2, s.label[S.lang]);
        name.textContent = ""; name.classList.add("blank"); control.append(box); }
      else { const select = make("select"); for (const [word, names] of Object.entries(s.choices)) select.append(new Option(names[S.lang], word));
        select.value = String(S.run[path]); select.addEventListener("change", () => { S.run[path] = select.value; seriesChanged(); }); control.append(select); }
      row.append(name, control, make("span", "reset off")); rows.append(row);
    }
    section.append(title, rows); props.append(section);
  }
}
function seriesEmpty() { const grid = $("#seriesgrid"); grid.replaceChildren(make("div", "empty", t("series.empty"))); S.seriesShown = 0; }
async function seriesRun() {
  const wanted = simulation();
  if (!wanted.rocks.length) { $("#seriesmessage").textContent = t("series.none"); return; }
  const answer = await api("/api/series/start", { name: S.run.name, simulation: wanted });
  if (answer.status === 409) { $("#seriesmessage").textContent = t("series.busy"); return; }
  const result = await answer.json();
  if (result.problems) { seriesProblems(result.problems); return; }
  seriesProblems([]); seriesEmpty(); $("#seriesgrid").replaceChildren(); S.seriesCards = null; $("#run").disabled = true;
  seriesWatch();
}
function seriesWatch() {
  clearInterval(S.seriesPoll);
  S.seriesPoll = setInterval(async () => {
    let now;
    try { now = await json("/api/series/state"); } catch { clearInterval(S.seriesPoll); return; }
    const bar = $("#seriesprogress"); bar.classList.toggle("hidden", !now.running);
    if (now.total) bar.firstChild.style.width = `${(100 * now.done) / now.total}%`;
    const made = now.made || [];
    // One card for each section planned, from the start: waiting, under way, done with its image.
    if (now.plan && !S.seriesCards) {
      const grid = $("#seriesgrid"); grid.replaceChildren(); S.seriesCards = {};
      for (const p of now.plan) {
        const card = make("div", "card waiting"); const ph = make("div", "ph"); const img = make("img"); img.alt = ""; img.classList.add("hidden");
        card.append(ph, img, make("b", null, rockName(p.rock)), make("span", "state", t("series.waiting")));
        grid.append(card); S.seriesCards[p.name] = card;
      }
    }
    const cards = S.seriesCards || {};
    const doing = now.running && now.plan && now.plan[now.done] ? now.plan[now.done].name : null;
    for (const [name, card] of Object.entries(cards)) if (card.classList.contains("doing") && name !== doing) { card.classList.remove("doing"); card.classList.add("waiting"); card.lastChild.textContent = t("series.waiting"); }
    if (doing && cards[doing] && !cards[doing].classList.contains("made")) { const c = cards[doing]; c.classList.remove("waiting"); c.classList.add("doing"); c.lastChild.textContent = t("series.doing"); }
    for (let i = S.seriesShown; i < made.length; i++) {
      let card = cards[made[i].name];
      if (!card) { card = make("div", "card"); const ph = make("div", "ph hidden"); const img0 = make("img"); img0.alt = ""; card.append(ph, img0, make("b", null, rockName(made[i].rock)), make("span", "state")); $("#seriesgrid").append(card); }
      card.classList.remove("waiting", "doing"); card.classList.add("made"); card.lastChild.textContent = t("series.madeone");
      const img = card.querySelector("img"), ph = card.querySelector(".ph");
      const view = Math.max(0, made[i].views.lastIndexOf("xpl") >= 0 ? made[i].views.indexOf("xpl") : 0);
      api(`/api/series/image?i=${i}&view=${view}`).then(async (r) => { if (r.ok) { img.src = URL.createObjectURL(await r.blob()); img.classList.remove("hidden"); ph.classList.add("hidden"); } }).catch(() => {});
    }
    S.seriesShown = made.length;
    const m = $("#seriesmessage");
    if (now.running) {
      // The section under way, what the engine does in it, and the time left once a section has been timed.
      const parts = [now.current ? t("series.slide", { i: now.current.index, t: now.total, r: rockName(now.current.rock) })
        : t("series.progress", { d: now.done, t: now.total })];
      if (now.step) parts.push(stepWords(now.step.name));
      if (now.left != null) parts.push(leftWords(now.left));
      m.textContent = parts.join(" · ");
    }
    else {
      clearInterval(S.seriesPoll);
      if (now.error) { m.textContent = t("series.error"); seriesProblems(now.error); }
      else if (now.stopped) m.textContent = t("series.stopped", { d: made.length });
      else if (now.total) m.textContent = t("series.finished", { t: now.total, f: now.folder });
    }
    $("#stop").disabled = !now.running; $("#sheet").disabled = !made.length; $("#run").disabled = !!now.running;
  }, 700);
}
async function seriesSheet() {
  const names = Object.fromEntries(S.info.gallery.map((g) => [g.name, rockName(g.name)]));
  const result = await json("/api/series/sheet", { names, language: S.lang, view: 1 });
  if (result.written) $("#seriesmessage").textContent = t("series.sheetdone", { f: result.written });
}
function showStudio(which) {
  S.studio = which;
  $$("#studios button").forEach((b) => b.classList.toggle("on", b.dataset.studio === which));
  $("#body").classList.toggle("hidden", which !== "rock"); $("#seriesbody").classList.toggle("hidden", which !== "series");
  $$(".rockonly").forEach((e) => e.classList.toggle("hidden", which !== "rock")); $$(".seriesonly").forEach((e) => e.classList.toggle("hidden", which !== "series"));
  $("#hint").classList.toggle("hidden", which !== "rock");
  if (which === "series") {
    message("");
    if (!S.run.name) S.run.name = S.lang === "fr" ? "serie_1" : "series_1";
    drawSeriesLeft(); drawSeriesProps(); if (!S.seriesShown) seriesEmpty(); drawDrawer(); seriesChanged(); seriesWatch();
  } else { drawDrawer(); fillField(); schedule(); }
}

// ---------- theme: dark or light, kept from one opening to the next; the first time, that of the computer
function theme(name) {
  const pick = name === "light" || name === "dark" ? name : (matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark");
  document.documentElement.dataset.theme = pick;
  if (name) localStorage.setItem("raylith.theme", pick);
  $$("#themes button").forEach((b) => b.classList.toggle("on", b.dataset.themePick === pick));
}

// ---------- start
async function start() {
  theme(localStorage.getItem("raylith.theme"));
  S.key = location.hash.slice(1) || sessionStorage.getItem("raylith.key") || "";
  sessionStorage.setItem("raylith.key", S.key);
  history.replaceState(null, "", location.pathname);           // the key does not stay in the address bar
  $$("[data-icon]").forEach((e) => { e.outerHTML = icon(e.dataset.icon); });
  const stored = localStorage.getItem("raylith.lang");
  await language(stored || ((navigator.language || "fr").startsWith("fr") ? "fr" : "en"));
  try { S.info = await json("/api/info"); } catch { return; }
  S.sheets = S.info.sheets;
  $("#engine").textContent = t("status.engine", { v: S.info.version });
  $("#version").textContent = S.info.version;
  fillMinerals(); fillField();
  $$("#level button").forEach((b) => b.classList.toggle("on", b.dataset.level === S.level));
  S.recipe = GENERAL(S.lang);
  drawAll(); tools(); schedule();
  showWelcome();

  $("#home").addEventListener("click", showWelcome);
  $("#theme").addEventListener("click", () => theme(document.documentElement.dataset.theme === "light" ? "dark" : "light"));
  $$("#themes button").forEach((b) => b.addEventListener("click", () => theme(b.dataset.themePick)));
  $$("#studios button").forEach((b) => b.addEventListener("click", () => showStudio(b.dataset.studio)));
  $("#run").addEventListener("click", seriesRun);
  $("#saveimage").addEventListener("click", saveImage);
  $("#help").addEventListener("click", () => { showStudio("rock"); tour(0); });
  $("#tourskip").addEventListener("click", () => tour(TOUR.length));
  $("#big").addEventListener("click", () => bigText(document.documentElement.dataset.size !== "large"));
  bigText(localStorage.getItem("raylith.size") === "large");
  $("#stop").addEventListener("click", () => json("/api/series/stop", {}));
  $("#sheet").addEventListener("click", seriesSheet);
  $("#new").addEventListener("click", () => load(GENERAL(S.lang)));
  $("#open").addEventListener("click", () => $("#filepick").click());
  $("#w-open").addEventListener("click", () => $("#filepick").click());
  $("#filepick").addEventListener("change", (e) => { if (e.target.files[0]) openFile(e.target.files[0]); e.target.value = ""; });
  $("#m-general").addEventListener("click", () => { load(GENERAL(S.lang)); closeVeil("#welcome"); });
  $("#m-choose").addEventListener("click", showGallery);
  $("#w-resume").addEventListener("click", () => { const last = localStorage.getItem("raylith.last"); if (last) { load(JSON.parse(last)); closeVeil("#welcome"); } });
  $("#gclose").addEventListener("click", () => closeVeil("#gallery"));
  $("#language").addEventListener("change", (e) => language(e.target.value));
  for (const id of ["#welcome", "#gallery", "#savebox"]) $(id).addEventListener("click", (e) => { if (e.target.id === id.slice(1)) closeVeil(id); });
  $("#undo").addEventListener("click", undo); $("#redo").addEventListener("click", redo);
  $("#save").addEventListener("click", showSave); $("#saveok").addEventListener("click", save); $("#savecancel").addEventListener("click", () => closeVeil("#savebox"));
  $("#savename").addEventListener("keydown", (e) => { if (e.key === "Enter") save(); });
  $$("#level button").forEach((b) => b.addEventListener("click", () => {
    S.level = b.dataset.level; localStorage.setItem("raylith.level", S.level);
    $$("#level button").forEach((x) => x.classList.toggle("on", x === b)); drawProps(); if (S.studio === "series") drawSeriesProps();
  }));
  $("#addmineral").addEventListener("change", (e) => {
    const name = e.target.value; if (!name) return;
    remember();
    const restAt = S.recipe.phases.findIndex((p) => p.fraction === "rest");
    const phase = { mineral: name, fraction: 0.05, habit: "anhedral", size_um: 400 };
    S.recipe.phases.splice(restAt >= 0 ? restAt : S.recipe.phases.length, 0, phase);
    S.selection = { kind: "phase", index: S.recipe.phases.indexOf(phase) };
    e.target.value = ""; changed(true);
  });
  $("#stage").addEventListener("input", (e) => setStage(Number(e.target.value), "preview"));
  $("#stage").addEventListener("change", (e) => setStage(Number(e.target.value), "work"));
  $("#field").addEventListener("change", (e) => { S.pixel = Number(e.target.value); schedule(); });
  $("#sample").addEventListener("click", () => { S.seed = (S.seed % 100000) + 1; schedule(); });
  $$(".tab").forEach((b) => b.addEventListener("click", () => { S.tab = b.dataset.tab; drawDrawer(); }));
  $("#fold").addEventListener("click", () => { $("#drawer").classList.toggle("shut"); fillField(); schedule(); });
  $("#copy").addEventListener("click", async () => {
    try { await navigator.clipboard.writeText($("#yaml").textContent); } catch {
      const range = document.createRange(); range.selectNodeContents($("#yaml")); getSelection().removeAllRanges(); getSelection().addRange(range); document.execCommand("copy");
    }
    message(t("drawer.copied"));
  });
  for (const frame of $$(".frame")) {
    let drag = null;
    frame.addEventListener("pointerdown", (e) => { drag = { x: e.clientX, stage: S.stage }; frame.setPointerCapture(e.pointerId); frame.classList.add("dragging"); });
    frame.addEventListener("pointermove", (e) => { if (drag) { drag.moved = true; setStage(drag.stage + (e.clientX - drag.x) * 0.5, "preview"); } else hover(e); });
    frame.addEventListener("pointerup", () => { if (drag && drag.moved) setStage(S.stage, "work"); drag = null; frame.classList.remove("dragging"); });
    frame.addEventListener("pointerleave", () => { frame.querySelector(".hover").classList.add("hidden"); $("#hoverline").textContent = ""; });
  }
  let resized = 0;
  window.addEventListener("resize", () => { clearTimeout(resized); resized = setTimeout(() => { fillField(); schedule(); }, 300); });
  document.addEventListener("keydown", (e) => {
    if (e.target.matches("input[type=text]")) return;
    if (e.key === "Escape") ["#welcome", "#gallery", "#savebox"].forEach(closeVeil);
    if (S.studio !== "rock") return;
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z") { e.preventDefault(); e.shiftKey ? redo() : undo(); }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "y") { e.preventDefault(); redo(); }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") { e.preventDefault(); showSave(); }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "o") { e.preventDefault(); $("#filepick").click(); }
  });
}
start();
