// Paints what the Rust side says. Every change goes there as a message and
// comes back as a complete view (see `View` in src-tauri/src/lib.rs).
//
// window.__TAURI__ exists because tauri.conf.json sets app.withGlobalTauri,
// which keeps Node out of the toolchain.
const $ = (id) => document.getElementById(id);
const EXPORTS = ["css", "json"];

let view;
let sent = 0;

async function send(type, value) {
  const number = ++sent;
  try {
    const next = await window.__TAURI__.core.invoke("update", { message: type ? { type, value } : null });
    // A newer message is on its way back, with a newer view.
    if (number === sent) render(next, type);
  } catch (err) {
    $("notice").textContent = `Error: ${err}`;
  }
}

function button(label, onClick) {
  const el = document.createElement("button");
  el.type = "button";
  el.textContent = label;
  el.addEventListener("click", onClick);
  return el;
}

// Buttons and sliders that never change, built from the first view.
const choices = [];
const sliders = new Map();

function build() {
  const choice = (key, [value, label]) => {
    const el = button(label, () => send(key === "selected" ? "select" : key, value));
    choices.push({ el, key, value });
    return el;
  };
  for (const [title, items] of view.materials) {
    const heading = document.createElement("h2");
    heading.textContent = title;
    const row = document.createElement("div");
    row.className = "row wrap";
    row.append(...items.map((item) => choice("selected", item)));
    $("materials").append(heading, row);
  }
  $("backdrops").append(...view.backdrops.map((item) => choice("backdrop", item)));

  for (const { param, label, min, max, step } of view.sliders) {
    const row = document.createElement("label");
    const name = document.createElement("span");
    name.textContent = label;
    const input = document.createElement("input");
    Object.assign(input, { type: "range", min, max, step });
    const output = document.createElement("output");
    input.addEventListener("input", () => send("set", [param, input.valueAsNumber]));
    row.append(name, input, output);
    $("sliders").append(row);
    sliders.set(param, { input, output });
  }
}

function render(next, cause) {
  const first = !view;
  view = next;
  if (first) build();

  document.documentElement.style.colorScheme = view.dark ? "dark" : "light";
  document.body.style.color = view.ink;
  $("theme").textContent = view.dark ? "Dark" : "Light";
  $("controls").style.cssText = view.controls;

  $("preview").style.cssText = view.css;
  $("macChrome").hidden = view.chrome !== "mac";
  $("windowsChrome").hidden = view.chrome !== "windows";
  $("contrast").textContent = view.contrast;
  $("facts").textContent = view.facts;

  for (const { param, value } of view.sliders) {
    const { input, output } = sliders.get(param);
    input.value = value;
    output.textContent = value.toFixed(2);
  }

  $("saved").replaceChildren(
    ...view.saved.map(({ name, shown }, index) => {
      const pair = document.createElement("span");
      pair.className = "pair";
      const load = button(name, () => send("load_style", index));
      load.classList.toggle("primary", shown);
      const remove = button("×", () => send("delete_style", index));
      remove.setAttribute("aria-label", `Delete ${name}`);
      pair.append(load, remove);
      return pair;
    }),
  );
  if (cause === "load_style") $("styleName").value = view.style_name;
  $("save").textContent = view.name_taken ? "Replace saved style" : "Save style";
  $("save").disabled = !view.style_name.trim();
  $("notice").textContent = view.notice ?? "";

  for (const { el, key, value } of choices) {
    el.classList.toggle("primary", view[key] === value);
    el.setAttribute("aria-pressed", view[key] === value);
  }
  for (const el of document.querySelectorAll("[data-export]")) {
    el.dataset.label ??= el.textContent;
    const copied = view.copied === EXPORTS.indexOf(el.dataset.export);
    el.textContent = copied ? "Copied!" : el.dataset.label;
    el.classList.toggle("primary", copied);
  }
  for (const el of document.querySelectorAll("button")) {
    el.style.cssText = el.classList.contains("primary") ? view.button_primary : view.button;
  }
  $("previewPrimary").style.cssText = view.preview_button_primary;
  $("previewSecondary").style.cssText = view.preview_button;

  drawScene();
}

$("theme").addEventListener("click", () => send("toggle_theme"));
$("reset").addEventListener("click", () => send("reset"));
$("styleName").addEventListener("input", (event) => send("style_name", event.target.value));
$("saveForm").addEventListener("submit", (event) => {
  event.preventDefault();
  send("save_style");
});
for (const el of document.querySelectorAll("[data-export]")) {
  el.addEventListener("click", async () => {
    try {
      // The text is already here: the clipboard wants to be written during
      // the click, not after a round trip.
      await navigator.clipboard.writeText(view[el.dataset.export]);
      send("copied", EXPORTS.indexOf(el.dataset.export));
    } catch (err) {
      $("notice").textContent = `Not copied: ${err}`;
    }
  });
}

// --- The scene behind the panels, the same as in design-lab-iced ---------

const canvas = $("scene");
const context = canvas.getContext("2d");
let frame = 0;

const SCENES = {
  solid() {},
  cards(t, width, height) {
    const [cardWidth, pitch] = [220, 244];
    const offset = (t * 60) % (pitch * view.scene_shapes.length);
    for (let i = 0; i * pitch - offset < width; i++) {
      context.beginPath();
      context.roundRect(i * pitch - offset, height * 0.18, cardWidth, height * 0.42, 28);
      fillShape(i);
    }
  },
  orbs(t, width, height) {
    view.scene_shapes.forEach((_, i) => {
      const x = width * (0.5 + 0.42 * Math.sin(t * 0.3 + i * 1.3));
      const y = height * (0.5 + 0.38 * Math.cos(t * 0.23 + i * 2.1));
      context.beginPath();
      context.arc(x, y, 70 + 30 * Math.sin(t * 0.5 + i), 0, 2 * Math.PI);
      fillShape(i);
    });
  },
  stripes(t, width, height) {
    const [stripe, pitch, slant] = [56, 112, height * 0.5];
    const offset = (t * 50) % (pitch * view.scene_shapes.length);
    const start = Math.floor((offset - slant - stripe) / pitch);
    for (let i = start; i * pitch - offset < width; i++) {
      const x = i * pitch - offset + slant;
      context.beginPath();
      context.moveTo(x, 0);
      context.lineTo(x + stripe, 0);
      context.lineTo(x + stripe - slant, height);
      context.lineTo(x - slant, height);
      fillShape(i);
    }
  },
};

function fillShape(i) {
  const count = view.scene_shapes.length;
  context.fillStyle = view.scene_shapes[((i % count) + count) % count];
  context.fill();
}

function drawScene() {
  cancelAnimationFrame(frame);
  const { innerWidth: width, innerHeight: height, devicePixelRatio: scale } = window;
  const [w, h] = [Math.round(width * scale), Math.round(height * scale)];
  if (canvas.width !== w || canvas.height !== h) Object.assign(canvas, { width: w, height: h });
  context.setTransform(scale, 0, 0, scale, 0, 0);
  context.fillStyle = view.scene_base;
  context.fillRect(0, 0, width, height);
  SCENES[view.backdrop](performance.now() / 1000, width, height);
  // A solid scene never changes, so it needs no redraw clock.
  if (view.backdrop !== "solid") frame = requestAnimationFrame(drawScene);
}
window.addEventListener("resize", () => view && drawScene());

send();
