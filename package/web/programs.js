import { programGroups } from "./banks.js";
import { display_segments } from "./app.js";
import { request } from "./bridge.js";

const segments = ["5 2 25 2", "28 5 28 22", "28 28 28 45", "5 48 25 48",
  "2 28 2 45", "2 5 2 22", "5 25 25 25"];

export function programBar(error, reload, parts) {
  const heading = document.querySelector(".program h3");
  const display = document.querySelector("#digits");
  const keys = document.querySelector("#keys");
  const slots = document.querySelector("#slots");
  const write = document.querySelector("#write");
  const save = document.querySelector("rf-program-save");
  const fallback = document.querySelector(".program select");
  const selector = document.querySelector("rf-program-select");
  let selected, first, timeout, catalog = [], busy = false;
  function digit(container) {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "-1 -1 32 52");
    for (const line of segments) {
      const part = document.createElementNS(svg.namespaceURI, "polyline");
      part.setAttribute("points", line);
      svg.append(part);
    }
    container.append(svg);
    return svg;
  }
  const pixels = [...display.children].map(group => [digit(group), digit(group)]);

  function show() {
    const user = !parts.layered && !first && selected?.match(/^custom\.user-(\d{2})$/)?.[1];
    const number = part => first && parts.active === part ? first + "-" : user || parts.address(part);
    const address = number(parts.active);
    heading.textContent = parts.layered ? "BASE PROGRAM" : "PROGRAM";
    display.firstElementChild.hidden = !parts.layered;
    display.nextElementSibling.textContent = parts.layered ? "LOWER   UPPER" : user ? "USER MEMORY" : "PATCH NUMBER";
    for (const [i, part] of ["lower", "upper"].entries()) {
      const value = number(part);
      pixels[i].forEach((svg, position) => {
        const mask = display_segments("0123456789-ABCD".indexOf(value[position]));
        [...svg.children].forEach((bar, index) => bar.classList.toggle("lit", !!(mask & (1 << index))));
      });
    }
    display.setAttribute("aria-label", parts.layered ? "Lower " + number("lower") + " Upper " + number("upper") :
      (user ? "User memory " : "Patch number ") + address);
    for (const key of keys.children) {
      key.classList.toggle("active", !user && /^[1-8]/.test(address) && key.value === (first ?? address[1]));
    }
    for (const key of slots.children) {
      const program = catalog.find(sound => sound.id === key.value);
      key.disabled = !program;
      key.title = "User " + key.textContent + " · " + (program?.name ?? "Empty");
      key.setAttribute("aria-label", key.title);
      key.setAttribute("aria-pressed", String(selected === key.value));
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
      if (parts.layered && id.startsWith("jp-")) {
        await parts.selectNumber(id.slice(3));
        return;
      }
      const reselect = selected === id;
      await request("plugin.select_sound", { sound_id: id });
      if (reselect && selected === id) await reload();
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
  for (const letter of "ABCDEFGH") {
    const key = document.createElement("button");
    key.textContent = letter;
    key.value = "custom.user-0" + (slots.children.length + 1);
    key.onclick = () => { cancel(); select(key.value); };
    slots.append(key);
  }
  write.onclick = () => {
    cancel();
    save.open();
  };
  document.addEventListener("keydown", event => {
    if (event.key === "Escape") cancel();
    if (keys.contains(event.target) && /^[1-8]$/.test(event.key) && !event.repeat) enter(event.key);
  });
  customElements.whenDefined("rf-program-save").then(() => {
    write.disabled = false;
    write.title = "Save the current panel to user memory";
  });
  fallback.onchange = () => select(fallback.value);
  selector.addEventListener("rf-program-open", cancel);
  selector.addEventListener("rf-program-error", event => error(new Error(event.detail.error)));
  parts.onChange(() => {
    document.querySelector("#status").textContent = parts.voiceCount;
    cancel();
  });
  show();
  return ({ sounds = [], banks = [], selected_sound_id }) => {
    const useFallback = !customElements.get("rf-program-select");
    write.disabled = typeof save.open !== "function";
    write.title = write.disabled ? "Saving requires RackForge" : "Save the current panel to user memory";
    fallback.hidden = !useFallback;
    selector.hidden = useFallback;
    if (useFallback && JSON.stringify(catalog) !== JSON.stringify(sounds)) {
      fallback.replaceChildren(...programGroups(sounds, banks));
    }
    catalog = sounds;
    parts.catalog(sounds, banks);
    if (selected !== selected_sound_id) {
      selected = selected_sound_id;
      cancel();
    } else show();
  };
}
