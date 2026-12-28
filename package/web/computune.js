import { parameterChannel } from "./bridge.js";

// The processor owns the clock. A host poll can span two successive lamps.
// Briefly show the missed one without running an independent tuning timer.
export function bindComputune(targets, indices, error) {
  const button = targets.get("computune");
  const module = targets.get("tuning-progress");
  const keys = document.querySelector("#keys");
  const heading = document.querySelector(".address h3");
  const legend = heading.textContent;
  const prompt = "Computune · Retune all 16 oscillators";
  button.dataset.rackforgeParameterIndex = indices.get("computune");
  const command = parameterChannel(indices.get("computune"), () => {}, error);
  let previous = 0, pending;
  button.onclick = () => command.immediate(1);

  function display(step) {
    const scanning = step > 0;
    const fault = step > 48;
    const core = (step - 1) % 16;
    const voice = "ABCDEFGH"[Math.floor(core / 2)];
    const vco = 1 + core % 2;
    const phase = fault ? "CHECK" : step > 32 ? "TUNE" : step > 16 ? "PASS 2" : "PASS 1";
    button.title = fault ? "Press TUNE to skip this oscillator" : prompt;
    button.disabled = scanning && !fault;
    button.classList.toggle("lit", scanning && !fault && core % 4 < 2);
    button.parentElement.classList.toggle("fault", fault);
    module.textContent = scanning ? voice + vco : "";
    heading.textContent = scanning ? phase + " · " + voice + " · VCO-" + vco : legend;
    keys.inert = scanning;
    for (const key of keys.children) {
      key.toggleAttribute("data-dark", scanning);
      key.toggleAttribute("data-scanning", scanning && Number(key.value) === 1 + core % 8);
    }
  }

  function accept(step) {
    if (!Number.isInteger(step) || step < 0 || step > 64) return;
    clearTimeout(pending);
    if (step === previous + 2 && previous > 0 && step <= 48 && step !== 33) {
      display(step - 1);
      pending = setTimeout(() => display(step), 40);
    } else display(step);
    previous = step;
  }

  return new Map([
    ["computune", command],
    ["tuning-progress", { accept, retire() { clearTimeout(pending); previous = 0; } }],
  ]);
}
