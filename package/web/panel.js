const protocol = "rackforge.plugin.web@1",
  status = document.querySelector("#status");
const pending = new Map(),
  controls = new Map();
let serial = 0;
function request(method, params = {}) {
  const request_id = "rf8-" + ++serial;
  return new Promise((resolve, reject) => {
    pending.set(request_id, { resolve, reject });
    parent.postMessage(
      { protocol, kind: "request", method, params, request_id },
      "*",
    );
  });
}
const labels = {
  "control-path": ["Direct", "14-bit", "12-bit"],
  "output-noise": ["Off", "Lynx ref"],
  "output-jack": ["Mix", "Line", "XLR", "Phones"],
  "line-pad": ["0 dB", "−20 dB"],
  "phones-level": ["Low", "Medium", "High"],
  "mixer-board": ["Late", "Early", "Match Noise"],
  "lower-noise-board": ["Follow", "Late", "Early"],
  "noise-board": ["Late", "Early"],
  "pad-hold": ["Off", "On"],
  "pad-pitch-profile": ["Circuit", "Reid JP-8"],
  "envelope-one-polarity": ["Normal", "Inverted"],
  "envelope-one-key-follow": ["Off", "On"],
  "envelope-two-key-follow": ["Off", "On"],
  "oscillator-two-low-range": ["Normal", "Low"],
  "pitch-modulation-target": ["Both", "VCO I", "VCO II"],
  "pwm-source": ["LFO", "Manual", "Env I"],
  "oscillator-one-waveform": ["Triangle", "Saw", "Pulse", "Square"],
  "oscillator-two-waveform": ["Sine", "Saw", "Pulse", "Noise"],
  "arp-clock": ["DIN", "CC119", "Local"],
  "playback-direction": ["Up", "Down", "Up+Dn", "Random"],
  "clock-division": ["1/8", "1/8 T", "1/16"],
  "lfo-shape": ["Sine", "Ramp", "Square", "S&H"],
  "filter-envelope-source": ["Env I", "Env II"],
  "oscillator-sync": ["Off", "On"],
  "arpeggiator-enabled": ["Off", "On"],
  "vca-lfo-modulation": ["Off", "1", "2", "3"],
  "vcf-calibration": ["Late", "Early"],
  "filter-slope": ["12 dB", "24 dB"],
};
function error(failure) {
  status.textContent = failure.message;
}
function element(tag, box, text = "") {
  const elementNode = document.createElement(tag);
  elementNode.textContent = text;
  box.append(elementNode);
  return elementNode;
}
async function refresh() {
  const { schema, values } = await request("plugin.parameters");
  const main = document.querySelector("main");
  main.replaceChildren();
  controls.clear();
  for (const page of schema.pages) {
    const section = element("section", main);
    element("h2", section, page.name);
    const group = element("div", section);
    group.className = "group";
    for (const parameter of schema.parameters.filter(
      (controlValue) => controlValue.page === page.id,
    )) {
      const label = element(
        "label",
        group,
        parameter.id === "filter-slope" ? "Slope" : parameter.name,
      );
      const input = element("input", label);
      Object.assign(input, {
        type: "range",
        min: parameter.kind.minimum,
        max: parameter.kind.maximum,
        step: parameter.kind.step,
      });
      input.setAttribute("aria-label", page.name + " " + parameter.name);
      const display = element("output", label);
      const show = (controlValue) => {
        input.value = controlValue;
        display.value =
          labels[parameter.id]?.[Math.round(controlValue)] ??
          Number(controlValue).toFixed(parameter.kind.step === 1 ? 0 : 2);
        input.setAttribute("aria-valuetext", display.value);
      };
      controls.set(parameter.index, show);
      show(
        values?.find((controlValue) => controlValue.index === parameter.index)
          ?.value ?? parameter.kind.default,
      );
      input.oninput = () => {
        const value = Number(input.value);
        show(value);
        request("plugin.set_parameter", {
          parameter_index: parameter.index,
          value,
        }).catch(error);
      };
    }
  }
  status.textContent = "8 VOICES";
}
let catalogKey;
function updatePrograms({ sounds = [], selected_sound_id }) {
  const navigation = document.querySelector("nav");
  const key = JSON.stringify(sounds.map(({ id, name }) => [id, name]));
  if (key !== catalogKey) {
    navigation.replaceChildren();
    sounds.forEach(({ id, name }, index) => {
      const button = element("button", navigation);
      element("span", button, String(index + 1).padStart(2, "0"));
      button.append(name);
      button.dataset.soundId = id;
      button.onclick = async () => {
        try {
          await request("plugin.select_sound", { sound_id: id });
          await refresh();
        } catch (failure) {
          error(failure);
        }
      };
    });
    catalogKey = key;
  }
  for (const button of navigation.children) {
    button.setAttribute(
      "aria-pressed",
      String(button.dataset.soundId === selected_sound_id),
    );
  }
}
window.addEventListener("message", ({ source, data: message }) => {
  if (source !== parent || message?.protocol !== protocol) return;
  if (message.kind === "context") {
    updatePrograms(message.instance ?? {});
    if (!controls.size) refresh().catch(error);
  }
  if (message.kind === "parameter_changed")
    controls.get(message.parameter_index)?.(message.value);
  if (message.kind === "response") {
    const job = pending.get(message.request_id);
    if (!job) return;
    pending.delete(message.request_id);
    if (message.ok) job.resolve(message.result);
    else job.reject(new Error(message.error ?? "Host error"));
  }
});
parent.postMessage({ protocol, kind: "ready" }, "*");
