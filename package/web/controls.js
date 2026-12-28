import { actuator_y, travel_fraction, readout } from "./app.js";
import { parameterChannel } from "./bridge.js";
import { labels } from "./labels.js";

function drag(lane, input, edit, stepped) {
  const art = lane.querySelector("svg");
  let pointer, offset;
  const position = event => {
    const bounds = art.getBoundingClientRect();
    return 304 * (event.clientY - bounds.top) / bounds.height;
  };
  function move(event) {
    if (event.pointerId !== pointer) return;
    const fraction = travel_fraction(position(event) - offset, stepped);
    const start = Number(input.min), step = Number(input.step);
    const stops = Math.round((input.max - start) * fraction / step);
    edit(Number((start + stops * step).toFixed(6)));
  }
  input.onpointerdown = event => {
    if (pointer !== undefined || !event.isPrimary || event.button !== 0) return;
    event.preventDefault();
    input.focus({ preventScroll: true });
    input.setPointerCapture(event.pointerId);
    pointer = event.pointerId;
    const current = (input.valueAsNumber - input.min) / (input.max - input.min);
    const delta = position(event) - actuator_y(current, stepped);
    offset = Math.abs(delta) <= (stepped ? 22 : 16) ? delta : 0;
    lane.classList.add("dragging");
    if (Math.abs(delta) > (stepped ? 22 : 16)) move(event);
  };
  input.onpointermove = move;
  input.onlostpointercapture = () => {
    pointer = undefined;
    lane.classList.remove("dragging");
  };
  input.onpointerup = event => {
    if (pointer === event.pointerId) input.releasePointerCapture(pointer);
  };
}

export function bindControl(lane, parameter, error) {
  const { id, index, kind, name } = parameter;
  const input = lane.querySelector("input,button");
  const output = lane.querySelector("output");
  const toggle = input.tagName === "BUTTON";
  const moving = lane.querySelector(".moving");
  const stepped = lane.classList.contains("steps");
  const module = lane.closest("section").getAttribute("aria-label");
  const legend = { "filter-envelope-depth": "Envelope modulation", "filter-slope": "Slope" }[id] ?? name;
  const title = legend.startsWith(module + " ") ? legend : module + " " + legend;
  input.setAttribute("aria-label", title);
  lane.dataset.rackforgeParameterIndex = index;
  if (!toggle) Object.assign(input, { min: kind.minimum, max: kind.maximum, step: kind.step });
  function paint(value) {
    const text = readout(id, value) || labels[id]?.[Math.round(value)] ||
      value.toFixed(kind.step === 1 ? 0 : kind.step < 0.01 ? 3 : 2);
    output.value = text;
    if (toggle) {
      input.setAttribute("aria-checked", String(value === 1));
      input.setAttribute("aria-label", title + " " + text);
      lane.classList.toggle("down", value === 1);
    } else {
      input.value = value;
      input.setAttribute("aria-valuetext", text);
      if (moving) {
        const fraction = (value - kind.minimum) / (kind.maximum - kind.minimum);
        moving.setAttribute("transform", "translate(0 " + actuator_y(fraction, stepped) + ")");
      }
    }
  }
  const channel = parameterChannel(index, paint, error);
  if (toggle) {
    input.onclick = () => channel.edit(Number(input.getAttribute("aria-checked") !== "true"));
  } else {
    input.oninput = () => channel.edit(input.valueAsNumber);
    if (moving) drag(lane, input, channel.edit, stepped);
  }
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
    if (group.children.length > 1) extended.append(group);
  }
}
