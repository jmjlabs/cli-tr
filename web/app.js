import init, { run_tr } from "./pkg/cli_tr.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const cmdBadge = document.getElementById("cmdBadge");
const set1El = document.getElementById("set1");
const set2El = document.getElementById("set2");
const flagD = document.getElementById("flagD");
const flagS = document.getElementById("flagS");
const inputEl = document.getElementById("inputText");
let ready = false;

const PRESETS = {
  upper: { s1: "[:lower:]", s2: "[:upper:]", d: false, s: false },
  del: { s1: "0-9", s2: " ", d: true, s: true },
  squeeze: { s1: " ", s2: "", d: false, s: true },
};

function run() {
  if (!ready) return;
  const res = JSON.parse(run_tr(inputEl.value, set1El.value, set2El.value, flagD.checked, flagS.checked));
  const f = [flagD.checked && "d", flagS.checked && "s"].filter(Boolean).join("");
  cmdBadge.textContent = `cli-tr${f ? " -" + f : ""} '${set1El.value}'${set2El.value ? " '" + set2El.value + "'" : ""}`;
  terminalEl.textContent = res.ok ? res.output : `cli-tr: ${res.error}`;
}

for (const btn of document.querySelectorAll("[data-preset]")) {
  btn.addEventListener("click", () => {
    const p = PRESETS[btn.dataset.preset];
    if (!p) return;
    set1El.value = p.s1;
    set2El.value = p.s2;
    flagD.checked = p.d;
    flagS.checked = p.s;
    run();
  });
}
for (const el of [set1El, set2El, inputEl]) el.addEventListener("input", run);
for (const el of [flagD, flagS]) el.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
