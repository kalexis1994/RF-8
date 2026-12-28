import init, { faceplate } from "./app.js";
import { connect, request } from "./bridge.js";
import { bindControl, remainingControls } from "./controls.js";
import { bindPerformance } from "./performance.js";
import { programBar } from "./programs.js";

const voice = document.querySelector("#voice");
const status = document.querySelector("#status");
const channels = new Map();
const changes = new Map();
let revision = 0, activeSound, loading = false;

function error(failure) {
  status.textContent = failure.message;
  status.classList.add("error");
}
function mount(schema) {
  const targets = new Map([...voice.querySelectorAll("[data-control]")].map(lane => [lane.dataset.control, lane]));
  if ([...targets.keys()].some(id => !schema.parameters.some(item => item.id === id))) {
    throw new Error("Incompatible RF-8 parameters");
  }
  remainingControls(schema, targets);
  for (const parameter of schema.parameters) {
    const target = targets.get(parameter.id);
    const bind = target.hasAttribute("data-action") ? bindPerformance : bindControl;
    channels.set(parameter.index, bind(target, parameter, error, targets));
  }
}

async function load() {
  const token = ++revision;
  loading = true;
  changes.clear();
  for (const channel of channels.values()) channel.retire();
  voice.inert = document.querySelector("#extended").inert = true;
  try {
    const { schema, values } = await request("plugin.parameters");
    if (token !== revision) return;
    if (!channels.size) mount(schema);
    const snapshot = new Map((values ?? []).map(item => [item.index, item.value]));
    for (const { index, kind } of schema.parameters) {
      channels.get(index).accept(changes.get(index) ?? snapshot.get(index) ?? kind.default);
    }
    status.textContent = "8 VOICES";
    status.classList.remove("error");
    voice.inert = document.querySelector("#extended").inert = false;
  } catch (failure) {
    if (token === revision) {
      activeSound = undefined;
      error(failure);
    }
  } finally {
    if (token === revision) loading = false;
  }
}

async function start() {
  await init();
  voice.innerHTML = faceplate();
  const programs = programBar(error, load);
  const views = document.querySelectorAll(".views button");
  for (const button of views) {
    button.onclick = () => {
      for (const view of views) {
        view.setAttribute("aria-pressed", String(view === button));
        document.getElementById(view.getAttribute("aria-controls")).hidden = view !== button;
      }
    };
  }
  connect(({ instance = {}, host }) => {
    document.documentElement.dataset.lighting = host?.lighting ?? "day";
    programs(instance);
    if ((!channels.size && !loading) || activeSound !== instance.selected_sound_id) {
      activeSound = instance.selected_sound_id;
      load();
    }
  }, (index, value) => {
    if (loading) changes.set(index, value);
    else channels.get(index)?.accept(value);
  });
}
start().catch(error);
