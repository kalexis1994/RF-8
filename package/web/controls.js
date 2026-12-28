import { actuator_y, physical_position, dial_degrees, readout } from "./app.js";
import { bindGesture } from "./gestures.js";
import { parameterChannel } from "./bridge.js";
import { labels } from "./labels.js";

// PLAY gestures use numeric positions even for named RackForge selectors.
export function numericKind(kind) {
  switch (kind.type) {
    case "boolean": return { minimum: 0, maximum: 1, step: 1, default: Number(kind.default) };
    case "enum": return { minimum: 0, maximum: kind.choices.length - 1, step: 1, default: kind.default };
    case "trigger": return { minimum: 0, maximum: 1, step: 1, default: 0 };
    default: return kind;
  }
}

export function bindControl(lane, parameter, error, targets) {
  const { id, index, kind, name } = parameter;
  const input = lane.querySelector("input,button");
  const output = lane.querySelector("output");
  const positions = lane.dataset.positions;
  const manual = id === "pulse-width";
  const bias = manual && document.querySelector(parameter.page === "lower" ? "#lower-bias" : "#bias");
  const dial = lane.classList.contains("dial");
  const toggle = input.tagName === "BUTTON";
  const moving = lane.querySelector(".moving");
  const stepped = lane.classList.contains("steps");
  const module = lane.closest("section").getAttribute("aria-label");
  const legend = { "filter-envelope-depth": "Envelope modulation", "filter-slope": "Slope" }[id] ?? name;
  const title = legend.startsWith(module + " ") ? legend : module + " " + legend;
  input.setAttribute("aria-label", title);
  lane.dataset.rackforgeParameterIndex = index;
  const limits = { min: kind.minimum, max: kind.maximum, step: kind.step };
  if (!toggle) Object.assign(input, manual ? { min: 0, max: 255, step: 1 } : limits);
  if (bias) {
    Object.assign(bias, limits);
    bias.dataset.rackforgeParameterIndex = index;
  }
  function paint(value) {
    const text = readout(id, value) || labels[id]?.[Math.round(value)] ||
      value.toFixed(kind.step === 1 ? 0 : kind.step < 0.01 ? 3 : 2);
    output.value = text;
    if (toggle) {
      input.setAttribute("aria-checked", String(value === 1));
      input.setAttribute("aria-label", title + " " + text);
      lane.classList.toggle("down", value === 1);
    } else {
      const fraction = physical_position(id, value, kind.minimum, kind.maximum);
      input.dataset.fraction = fraction;
      if (manual) input.dataset.code = Math.round(fraction * 255);
      input.setAttribute("aria-valuetext", text);
      if (positions) {
        const slot = positions.indexOf(String(Math.round(value)));
        lane.dataset.slot = input.value = slot;
        if (id === "pwm-source") {
          targets.get("pulse-width").hidden = value !== 1;
          targets.get("pulse-width-modulation").hidden = value === 1;
        }
      } else input.value = manual ? input.dataset.code : value;
      if (bias) {
        bias.value = value;
        bias.nextElementSibling.value = text;
      }
      if (dial) moving.setAttribute("transform", "rotate(" + dial_degrees(id, fraction) + ")");
      else if (moving) moving.setAttribute("transform", "translate(0 " + actuator_y(fraction, stepped) + ")");
    }
  }
  const channel = parameterChannel(index, paint, error);
  if (toggle) {
    input.onclick = () => channel.edit(Number(input.getAttribute("aria-checked") !== "true"));
  } else if (moving || positions) {
    bindGesture(lane, input, parameter, channel.edit);
    if (id === "master-tune-hz" || id === "part-balance") {
      input.title = id === "part-balance" ? "Double-click to center the balance" : "Double-click to center at 440 Hz";
      input.ondblclick = () => channel.edit(kind.default);
    }
  } else input.oninput = () => channel.edit(input.valueAsNumber);
  if (bias) bias.oninput = () => channel.edit(bias.valueAsNumber);
  paint(kind.default);
  return channel;
}

export function remainingControls(schema, targets) {
  const extended = document.querySelector("#extended");
  for (const page of schema.pages) {
    const group = document.createElement("section");
    group.setAttribute("aria-label", page.name);
    const title = document.createElement("h2");
    title.textContent = page.name;
    group.append(title);
    for (const param of schema.parameters) {
      if (param.page !== page.id || targets.has(param.id)) continue;
      const label = document.createElement("label");
      label.append(param.name, document.createElement("input"), document.createElement("output"));
      label.querySelector("input").type = "range";
      group.append(label);
      targets.set(param.id, label);
    }
    if (page.id === "motion") {
      // The original slider ends at a square wave. Retain the full RF-8 duty range as a trim.
      const label = document.createElement("label");
      label.innerHTML = 'Pulse bias<input id="bias" type="range" aria-label="Pulse bias"><output></output>';
      const lower = label.cloneNode(true);
      lower.querySelector("input").id = "lower-bias";
      lower.hidden = true;
      group.append(label, lower);
    }
    if (group.children.length > 1) extended.append(group);
  }
}
