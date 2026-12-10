import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { fill, fillPages, type Block, type Page } from "./blocks";

const zone = document.querySelector<HTMLElement>("#notes-zone");
const general = document.querySelector<HTMLElement>("#notes-general");

function applyOpacity(opacity: number) {
  document.documentElement.style.setProperty("--opacity", String(opacity));
}

function showTab(name: string) {
  if (!zone || !general) {
    return;
  }
  zone.hidden = name !== "zone";
  general.hidden = name !== "general";
  document.querySelectorAll<HTMLButtonElement>(".tabs button").forEach((button) => {
    button.dataset.on = button.dataset.tab === name ? "true" : "false";
  });
}

document.querySelectorAll<HTMLButtonElement>(".tabs button").forEach((button) => {
  button.addEventListener("click", () => {
    showTab(button.dataset.tab ?? "zone");
  });
});

type Slide = {
  image: string | null;
  text: string;
  missing: boolean;
  blocks: Block[];
  general: Page[];
};

function render(slide: Slide) {
  if (!zone || !general) {
    return;
  }
  fillPages(general, slide.general ?? []);
  fill(zone, slide.blocks ?? []);
  if (zone.childElementCount === 0 && slide.text) {
    const line = document.createElement("p");
    line.textContent = slide.text;
    zone.append(line);
  }
  if (zone.childElementCount === 0) {
    const line = document.createElement("p");
    line.textContent = slide.missing ? "Rien pour cette zone." : "";
    if (line.textContent) {
      zone.append(line);
    }
  }
}

void listen<number>("opacity", (event) => {
  applyOpacity(event.payload);
});

void listen<string>("notes-phase", (event) => {
  document.body.dataset.phase = event.payload;
});

document.querySelector("#padlock")?.addEventListener("pointerdown", (event) => {
  event.preventDefault();
  void invoke("begin_notes_lock");
});

void listen<Slide>("slide", (event) => {
  render(event.payload);
}).finally(() => {
  void invoke<Slide>("notes_ready").then(render);
});

document.querySelector("#close-notes")?.addEventListener("click", () => {
  void invoke("set_notes", { open: false });
});

document.querySelector("#notes-drag")?.addEventListener("pointerdown", (event) => {
  event.preventDefault();
  void getCurrentWindow().startDragging();
});

document.querySelectorAll<HTMLElement>(".edge").forEach((edge) => {
  edge.addEventListener("pointerdown", (event) => {
    event.preventDefault();
    const name = edge.dataset.edge;
    if (name) {
      void invoke("begin_resize", { edge: name, target: "notes" });
    }
  });
});
