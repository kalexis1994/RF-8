import { parameterChannel } from "./bridge.js";
import { labels } from "./labels.js";

// Momentary controls must send both edges, even for a tap shorter than one frame.
function bindSpring(target, pad, channel) {
  let pointer, key;
  function move(event) {
    if (event.pointerId !== pointer || pad) return;
    const slot = target.querySelector(".slot").getBoundingClientRect();
    const bend = (event.clientX - slot.left - slot.width / 2) / (slot.width * 0.4);
    channel.edit(Math.max(-1, Math.min(1, Number(bend.toFixed(3)))));
  }
  function release() {
    if (pointer === undefined && !key) return;
    if (pointer !== undefined && target.hasPointerCapture(pointer)) target.releasePointerCapture(pointer);
    pointer = key = undefined;
    channel.immediate(0);
  }
  target.onpointerdown = event => {
    if (pointer !== undefined || key || event.button !== 0) return;
    event.preventDefault();
    target.focus({ preventScroll: true });
    pointer = event.pointerId;
    target.setPointerCapture(pointer);
    if (pad) channel.immediate(1);
    else move(event);
  };
  target.onpointermove = move;
  target.onpointerup = target.onpointercancel = target.onlostpointercapture = event => {
    if (pointer === event.pointerId) release();
  };
  target.onkeydown = event => {
    const directions = pad ? { " ": 1, Enter: 1 } : { ArrowLeft: -1, ArrowRight: 1 };
    if (!Object.hasOwn(directions, event.key)) return;
    event.preventDefault();
    if (event.repeat || key || pointer !== undefined) return;
    key = event.key;
    channel.immediate(directions[key] * (!pad && event.shiftKey ? 0.25 : 1));
  };
  target.onkeyup = event => { if (event.key === key) release(); };
  target.onblur = release;
  target.closest("#voice").addEventListener("sectionchange", release);
  window.addEventListener("blur", release);
  window.addEventListener("pagehide", release);
  document.addEventListener("visibilitychange", () => { if (document.hidden) release(); });
  const retire = channel.retire;
  channel.retire = () => {
    pointer = key = undefined;
    retire();
  };
}

export function bindPerformance(target, { id, index, name, kind }, error, targets, parts) {
  const { action } = target.dataset;
  const buttons = target.querySelectorAll("button");
  target.dataset.rackforgeParameterIndex = index;
  function paint(value) {
    if (action === "spring") {
      target.style.setProperty("--bend", value);
      target.setAttribute("aria-valuenow", value);
      target.setAttribute("aria-valuetext", Math.round(value * 100) + "%");
    } else if (action === "pad") {
      target.setAttribute("aria-pressed", String(value === 1));
    } else {
      for (const button of buttons) {
        const active = action === "latch" ? value === 1 : Number(button.value) === value;
        button.setAttribute("aria-pressed", String(active));
      }
      if (id === "assign-mode") parts.changeAssignment(value);
      if (id === "key-mode") parts.changeMode(value);
      if (id === "arp-clock") {
        targets.get("tempo-bpm").classList.toggle("inactive", value !== 2);
        targets.get("clock-division").classList.toggle("inactive", value === 1);
      }
    }
  }
  const channel = parameterChannel(index, paint, error);
  if (action === "spring" || action === "pad") bindSpring(target, action === "pad", channel);
  else for (const button of buttons) {
    const latch = action === "latch";
    const title = latch ? name : name + " " + (labels[id]?.[button.value] ?? button.textContent);
    button.setAttribute("aria-label", title);
    button.title = title;
    button.onclick = () => channel.edit(latch ? Number(button.getAttribute("aria-pressed") !== "true") : Number(button.value));
  }
  paint(kind.default);
  return channel;
}
