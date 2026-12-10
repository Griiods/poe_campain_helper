import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

const input = document.querySelector<HTMLInputElement>("#opacity");
const output = document.querySelector("#opacity-value");

function show(opacity: number) {
  if (input) {
    input.value = String(opacity);
  }
  if (output) {
    output.textContent = `${Math.round(opacity * 100)} %`;
  }
}

void listen<number>("opacity", (event) => {
  show(event.payload);
});

input?.addEventListener("input", () => {
  show(Number(input.value));
});

input?.addEventListener("change", () => {
  void invoke("set_opacity", { opacity: Number(input.value) });
});

document.querySelector("#back")?.addEventListener("click", () => {
  void invoke("return_to_app");
});

const status = document.querySelector("#guide-status");
const popOut = document.querySelector<HTMLInputElement>("#pop-out");

function report(error: unknown) {
  if (!status) {
    return;
  }
  status.textContent = typeof error === "string" ? error : "Le guide n'a pas pu être lu.";
}

document.querySelector("#load-guide")?.addEventListener("click", () => {
  void invoke<boolean>("pick_guide")
    .then((loaded) => {
      if (status && loaded) {
        status.textContent = "Guide chargé.";
      }
    })
    .catch(report);
});

document.querySelector("#reload-guide")?.addEventListener("click", () => {
  void invoke("reload_guide")
    .then(() => {
      if (status) {
        status.textContent = "Guide rechargé.";
      }
    })
    .catch(report);
});

popOut?.addEventListener("change", () => {
  void invoke("set_notes", { open: popOut.checked });
});

void listen<boolean>("notes", (event) => {
  if (popOut) {
    popOut.checked = event.payload;
  }
});
