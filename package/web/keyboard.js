import { patchAddress, patchIndex, programGroups } from "./banks.js";
import { split_note } from "./app.js";
import { parameterChannel, request } from "./bridge.js";
import { bindControl } from "./controls.js";

export function bindSplitPoint(target, parameter, error) {
  target.dataset.rackforgeParameterIndex = parameter.index;
  const piano = target.querySelector("svg");
  const output = target.querySelector("output");
  const steps = target.querySelectorAll(".split-step");
  let active, pointer;
  const channel = parameterChannel(parameter.index, key => {
    active = key;
    for (const step of steps) {
      const next = key + Number(step.value);
      step.disabled = next < parameter.kind.minimum || next > parameter.kind.maximum;
    }
    output.value = split_note(key);
    piano.setAttribute("aria-valuenow", key);
    piano.setAttribute("aria-valuetext", output.value + " · MIDI " + key);
    for (const note of piano.children) {
      const pitch = Number(note.dataset.key);
      note.classList.toggle("boundary", pitch === key);
      note.classList.toggle("below", pitch < key);
    }
  }, error);
  for (const step of steps) step.onclick = () => channel.edit(active + Number(step.value));
  const move = event => {
    if (pointer !== event.pointerId) return;
    const note = document.elementFromPoint(event.clientX, event.clientY);
    if (!piano.contains(note) || !note.dataset.key) return;
    const pitch = Number(note.dataset.key);
    if (pitch !== active) channel.edit(pitch);
  };
  piano.onpointerdown = event => {
    if (event.button || pointer !== undefined) return;
    pointer = event.pointerId;
    piano.setPointerCapture(pointer);
    piano.focus({ preventScroll: true });
    move(event);
  };
  piano.onpointermove = move;
  function release() {
    if (pointer !== undefined && piano.hasPointerCapture(pointer)) piano.releasePointerCapture(pointer);
    pointer = undefined;
  }
  piano.onlostpointercapture = release;
  target.closest("#voice").addEventListener("sectionchange", release);
  piano.onkeydown = event => {
    const step = event.shiftKey ? 12 : 1;
    const keys = { ArrowLeft: active - step, ArrowRight: active + step,
      ArrowDown: active - step, ArrowUp: active + step, Home: 36, End: 96 };
    if (!Object.hasOwn(keys, event.key)) return;
    event.preventDefault();
    channel.edit(Math.min(96, Math.max(36, keys[event.key])));
  };
  return channel;
}

// Each physical control has its own host index in each part. Keep both
// live so hidden-panel automation is visible as soon as PANEL MODE changes.
export function mountLower(voice, targets, schema, error) {
  const lanes = new Map();
  for (const strip of voice.querySelectorAll(".voice-patch")) {
    const lower = strip.cloneNode(true);
    strip.dataset.part = "upper";
    lower.dataset.part = "lower";
    lower.hidden = true;
    strip.after(lower);
    for (const lane of lower.querySelectorAll("[data-control]")) {
      lanes.set(lane.dataset.control, lane);
      targets.set("lower-" + lane.dataset.control, lane);
    }
  }
  for (const parameter of schema.parameters.filter(p => p.page === "lower")) {
    if (!targets.has(parameter.id)) throw new Error("Missing panel control " + parameter.id);
  }
  return parameter => {
    const id = parameter.id.slice("lower-".length);
    return bindControl(lanes.get(id), { ...parameter, id }, error, lanes);
  };
}

export function partPanel(voice, error, refreshPatches) {
  const panel = voice.querySelector(".edit-part");
  const buttons = panel.querySelectorAll("button");
  const selectors = new Map();
  const addresses = { upper: -1, lower: -1 };
  let mode = 0, assignment = 2, active = "upper", changed = () => {}, sounds = [], banks = [];
  const address = part => patchAddress(addresses[part]);
  function switchPanel(part) {
    const next = mode === 0 ? "upper" : part;
    if (next !== active) voice.dispatchEvent(new Event("sectionchange"));
    active = next;
    for (const strip of voice.querySelectorAll("[data-part]")) strip.hidden = strip.dataset.part !== active;
    for (const button of buttons) {
      button.disabled = !mode && button.value === "lower";
      button.setAttribute("aria-pressed", String(active === button.value));
    }
    document.querySelector("#bias").parentElement.hidden = active === "lower";
    document.querySelector("#lower-bias").parentElement.hidden = active === "upper";
    voice.querySelector('[data-control="lower-program"] select').disabled = mode === 0;
    voice.dataset.mode = ["whole","dual","split"][mode];
    voice.dataset.edit = active;
    changed();
  }
  for (const button of buttons) button.onclick = () => switchPanel(button.value);
  function populate(select) {
    const options = programGroups(sounds, banks, true);
    select.replaceChildren(new Option("Panel", "-1"), ...options);
    select.options[0].disabled = true;
  }
  async function choose(part, index) {
    if (!sounds.some(sound => patchIndex(sound.id) === index) || index < 0) return;
    const { parameter, select } = selectors.get(part);
    switchPanel(part);
    select.disabled = true;
    try {
      if (addresses[part] === index) {
        await request("plugin.set_parameter", { parameter_index: parameter.index, value: -1 });
      }
      await request("plugin.set_parameter", { parameter_index: parameter.index, value: index });
      await refreshPatches();
    } catch (failure) {
      select.value = addresses[part];
      error(failure);
    } finally { select.disabled = part === "lower" && !mode; }
  }
  return {
    get voiceCount() {
      if (assignment === 0) return mode ? "1 + 1 VOICES" : "1 VOICE";
      return mode ? "4 + 4 VOICES" : "8 VOICES";
    },
    changeAssignment(value) {
      if (assignment === value) return;
      assignment = value;
      changed();
    },
    get layered() { return mode !== 0; },
    get active() { return active; },
    address,
    onChange(handler) { changed = handler; },
    catalog(items, labels) {
      if (JSON.stringify(items) === JSON.stringify(sounds) && JSON.stringify(labels) === JSON.stringify(banks)) return;
      banks = labels;
      sounds = items;
      for (const [part, { select }] of selectors) {
        populate(select);
        select.value = addresses[part];
      }
    },
    selectNumber(number) {
      return choose(active, patchIndex("jp-" + number));
    },
    changeMode(value) {
      mode = value;
      switchPanel(active);
    },
    bind(target, parameter) {
      const part = parameter.id.split("-")[0];
      const select = target.querySelector("select");
      target.dataset.rackforgeParameterIndex = parameter.index;
      selectors.set(part, { select, parameter });
      populate(select);
      select.onchange = () => choose(part, Number(select.value));
      return {
        retire() {},
        accept(value) {
          addresses[part] = value;
          select.value = String(value);
          changed();
        },
      };
    },
  };
}
