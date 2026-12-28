import init, { faceplate } from "./app.js";
import { connect, request } from "./bridge.js";
import { bindControl, numericKind, remainingControls } from "./controls.js";
import { bindPerformance } from "./performance.js";
import { mountLower, partPanel, bindSplitPoint } from "./keyboard.js";
import { bindComputune } from "./computune.js";
import { programBar } from "./programs.js";

const voice = document.querySelector("#voice");
const status = document.querySelector("#status");
const channels = new Map();
const changes = new Map();
let parts, arpIndex, assignmentIndex;
const programIndices = new Set();
const patchControls = new Set();
let patchRevision = 0;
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
  const lower = mountLower(voice, targets, schema, error);
  const byId = new Map(schema.parameters.map(parameter => [parameter.id, parameter.index]));
  for (const { id, index, page } of schema.parameters) {
    if (page !== "lower") continue;
    patchControls.add(byId.get(id.slice(6)));
    patchControls.add(index);
  }
  arpIndex = byId.get("arpeggiator-enabled");
  assignmentIndex = byId.get("assign-mode");
  const tuning = bindComputune(targets, byId, error);
  remainingControls(schema, targets);
  for (const parameter of schema.parameters) {
    const target = targets.get(parameter.id);
    let channel;
    if (tuning.has(parameter.id)) channel = tuning.get(parameter.id);
    else if (parameter.page === "lower") channel = lower(parameter);
    else if (parameter.id === "split-point") channel = bindSplitPoint(target, parameter, error);
    else if (parameter.id.endsWith("-program")) {
      channel = parts.bind(target, parameter);
      programIndices.add(parameter.index);
    } else if (target.hasAttribute("data-action")) {
      channel = bindPerformance(target, parameter, error, targets, parts);
    } else channel = bindControl(target, parameter, error, targets);
    channels.set(parameter.index, channel);
  }
}

// A part change updates the 39 related values inside the processor. Leave
// live gestures and the host program session untouched.
async function refreshPatches() {
  const token = ++patchRevision;
  try {
    const { values } = await request("plugin.parameters");
    if (token !== patchRevision || loading) return;
    for (const { index, value } of values) {
      if (index === assignmentIndex || programIndices.has(index) || patchControls.has(index)) channels.get(index)?.accept(value);
    }
  } catch (failure) {
    if (token === patchRevision) error(failure);
  }
}

async function load() {
  patchRevision++;
  const token = ++revision;
  loading = true;
  changes.clear();
  for (const channel of channels.values()) channel.retire();
  voice.inert = document.querySelector("#extended").inert = true;
  try {
    const { schema, values } = await request("plugin.parameters");
    if (token !== revision) return;
    const parameters = schema.parameters.map(p => ({ ...p, kind: numericKind(p.kind) }));
    if (!channels.size) mount({ ...schema, parameters });
    const snapshot = new Map((values ?? []).map(item => [item.index, item.value]));
    for (const { index, kind } of parameters) {
      channels.get(index).accept(changes.get(index) ?? snapshot.get(index) ?? kind.default);
    }
    status.textContent = parts.voiceCount;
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
  parts = partPanel(voice, error, refreshPatches);
  const programs = programBar(error, load, parts);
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
    else if (programIndices.has(index)) refreshPatches();
    else {
      channels.get(index)?.accept(value);
      // Enabling the arpeggiator selects Poly-2 in the processor. Read back
      // the current assignment so later overrides and saved states still win.
      if (index === arpIndex && value === 1) refreshPatches();
    }
  });
}
start().catch(error);
