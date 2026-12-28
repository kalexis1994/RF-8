import { display_segments } from "./app.js";
import { request } from "./bridge.js";

const segments = ["5 2 25 2", "28 5 28 22", "28 28 28 45", "5 48 25 48",
  "2 28 2 45", "2 5 2 22", "5 25 25 25"];

export function programBar(error) {
  const display = document.querySelector("#digits");
  const keys = document.querySelector("#keys");
  const fallback = document.querySelector("select");
  const selector = document.querySelector("rf-program-select");
  let selected, first, timeout, catalog = [], busy = false;
  const digits = Array.from({ length: 2 }, () => {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "-1 -1 32 52");
    for (const line of segments) {
      const part = document.createElementNS(svg.namespaceURI, "polyline");
      part.setAttribute("points", line);
      svg.append(part);
    }
    display.append(svg);
    return svg;
  });

  function show() {
    const address = first ? first + "-" : selected?.match(/^jp-([1-8]{2})$/)?.[1] ?? "--";
    digits.forEach((svg, position) => {
      const mask = display_segments(Number(address[position]) || 10);
      [...svg.children].forEach((bar, index) => bar.classList.toggle("lit", !!(mask & (1 << index))));
    });
    display.setAttribute("aria-label", "Patch number " + address);
    for (const key of keys.children) {
      key.classList.toggle("active", key.value === (first ?? address[1]));
    }
    fallback.value = selected ?? "";
  }
  function cancel() {
    first = undefined;
    clearTimeout(timeout);
    show();
  }
  async function select(id) {
    if (busy) return;
    busy = true;
    try {
      await request("plugin.select_sound", { sound_id: id });
    } catch (failure) {
      error(failure);
    } finally {
      busy = false;
      cancel();
    }
  }
  function enter(digit) {
    if (busy) return;
    if (!first) {
      first = digit;
      timeout = setTimeout(cancel, 4000);
      show();
      return;
    }
    const id = "jp-" + first + digit;
    cancel();
    if (catalog.some(sound => sound.id === id)) select(id);
    else error(new Error("Patch unavailable"));
  }
  for (let i = 1; i <= 8; i++) {
    const key = document.createElement("button");
    key.value = key.textContent = String(i);
    key.onclick = () => enter(key.value);
    keys.append(key);
  }
  document.addEventListener("keydown", event => {
    if (event.key === "Escape") cancel();
    if (keys.contains(event.target) && /^[1-8]$/.test(event.key) && !event.repeat) enter(event.key);
  });
  fallback.onchange = () => select(fallback.value);
  selector.addEventListener("rf-program-open", cancel);
  selector.addEventListener("rf-program-error", event => error(new Error(event.detail.error)));
  show();
  return ({ sounds = [], selected_sound_id }) => {
    const useFallback = !customElements.get("rf-program-select");
    fallback.hidden = !useFallback;
    selector.hidden = useFallback;
    if (useFallback && JSON.stringify(catalog) !== JSON.stringify(sounds)) {
      fallback.replaceChildren(...sounds.map(sound => new Option(sound.name, sound.id)));
    }
    catalog = sounds;
    if (selected !== selected_sound_id) {
      selected = selected_sound_id;
      cancel();
    } else show();
  };
}
