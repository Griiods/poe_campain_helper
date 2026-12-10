import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

const root = document.body;

function applyPhase(phase: string) {
  root.dataset.phase = phase;
}

function applyOpacity(opacity: number) {
  document.documentElement.style.setProperty("--opacity", String(opacity));
}

const layout = document.querySelector<HTMLImageElement>("#layout");
const layoutLabel = document.querySelector<HTMLElement>("#layout-label");
const layoutText = document.querySelector<HTMLElement>("#layout-text");

function showText() {
  if (!layout || !layoutText) {
    return;
  }
  layout.hidden = true;
  if (layout.getAttribute("src")) {
    layout.removeAttribute("src");
  }
  const popped = root.dataset.notes === "open";
  layoutText.hidden = popped || layoutText.textContent === "";
}

if (layout) {
  layout.addEventListener("error", () => {
    if (layout.getAttribute("src")) {
      showText();
    }
  });
}

const dots = document.querySelector<HTMLElement>("#dots");
const prev = document.querySelector<HTMLButtonElement>("#prev");
const next = document.querySelector<HTMLButtonElement>("#next");

void Promise.all([
  listen<string>("phase", (event) => {
    applyPhase(event.payload);
  }),
  listen<number>("opacity", (event) => {
    applyOpacity(event.payload);
  }),
  listen<boolean>("guide", (event) => {
    root.dataset.guide = event.payload ? "on" : "off";
  }),
  listen<boolean>("notes", (event) => {
    root.dataset.notes = event.payload ? "open" : "closed";
    if (!layout || !layoutText || !layout.hidden) {
      return;
    }
    layoutText.hidden = event.payload || layoutText.textContent === "";
  }),
  listen<{
    image: string | null;
    label: string | null;
    text: string;
    index: number;
    count: number;
  }>("slide", (event) => {
  if (!layout || !layoutLabel || !layoutText || !dots) {
    return;
  }
  const slide = event.payload;
  layoutLabel.textContent = slide.label ?? "";
  layoutLabel.hidden = slide.label == null || slide.label === "";
  layoutText.textContent = slide.text;
  if (slide.image) {
    layoutText.hidden = true;
    layout.hidden = false;
    layout.src = slide.image;
  } else {
    showText();
  }
  const many = slide.count > 1;
  if (prev) {
    prev.hidden = !many;
  }
  if (next) {
    next.hidden = !many;
  }
  dots.replaceChildren();
  if (many) {
    for (let mark = 0; mark < slide.count; mark += 1) {
      const dot = document.createElement("i");
      if (mark === slide.index) {
        dot.dataset.on = "true";
      }
      dots.append(dot);
    }
  }
}),
  listen<{ zone_name: string; zone_id: string; level: number | null }>("campaign", (event) => {
    const bar = document.querySelector<HTMLElement>("#where");
    const zone = document.querySelector("#zone-name");
    const level = document.querySelector("#char-level");
    if (!bar || !zone || !level) {
      return;
    }
    const name = event.payload.zone_name;
    const value = event.payload.level;
    zone.textContent = name;
    level.textContent = value == null ? "Lvl unknown" : `niv. ${value}`;
    bar.hidden = false;
  }),
]).then(() => {
  void invoke("square_ready");
});

document.querySelector("#padlock")?.addEventListener("pointerdown", (event) => {
  event.preventDefault();
  void invoke("begin_padlock");
});

document.querySelector("#square-drag")?.addEventListener("pointerdown", (event) => {
  event.preventDefault();
  void invoke("begin_drag");
});

document.querySelector("#open-menu")?.addEventListener("click", () => {
  void invoke("open_menu");
});

document.querySelector("#close-app")?.addEventListener("click", () => {
  void invoke("quit");
});

document.querySelector("#load-square")?.addEventListener("click", () => {
  void invoke("open_menu");
});

prev?.addEventListener("pointerdown", (event) => {
  event.preventDefault();
  void invoke("step_slide", { delta: -1 });
});

next?.addEventListener("pointerdown", (event) => {
  event.preventDefault();
  void invoke("step_slide", { delta: 1 });
});

document.querySelector("#open-text")?.addEventListener("click", () => {
  void invoke("set_notes", { open: true });
});

document.querySelectorAll<HTMLElement>(".edge").forEach((edge) => {
  edge.addEventListener("pointerdown", (event) => {
    event.preventDefault();
    const name = edge.dataset.edge;
    if (name) {
      void invoke("begin_resize", { edge: name });
    }
  });
});
