import test from "node:test";
import assert from "node:assert/strict";

const messages = [];
const frames = new Map();
let nextFrame = 0;
globalThis.location = { origin: "https://host.test" };
globalThis.window = new EventTarget();
globalThis.parent = { postMessage(data) { messages.push(data); } };
globalThis.requestAnimationFrame = callback => {
  frames.set(++nextFrame, callback);
  return nextFrame;
};
globalThis.cancelAnimationFrame = id => frames.delete(id);
const { connect, parameterChannel } = await import("../../package/web/bridge.js");

function tick() {
  for (const [id, callback] of frames) {
    frames.delete(id);
    callback();
  }
  return messages.shift();
}

const protocol = "rackforge.plugin.web@1";
function receive(data, origin = location.origin) {
  const event = Object.assign(new Event("message"), { data: { protocol, ...data }, source: parent, origin });
  window.dispatchEvent(event);
}

const painted = [], errors = [];
const channel = parameterChannel(13, value => painted.push(value), error => errors.push(error.message));
connect(() => {}, (index, value) => {
  if (index === 13) channel.accept(value);
});
assert.equal(messages.shift().kind, "ready");

test("group pointer moves and keep only the latest unsent position", async () => {
  channel.accept(0);
  channel.edit(0.1);
  channel.edit(0.25);
  const first = tick();
  assert.deepEqual(first.params, { parameter_index: 13, value: 0.25 });
  channel.edit(0.5);
  channel.edit(0.75);
  assert.equal(tick(), undefined);
  receive({ kind: "response", request_id: first.request_id, ok: true, result: { value: 0.25 } });
  await Promise.resolve();
  assert.equal(painted.at(-1), 0.75);
  const last = tick();
  assert.equal(last.params.value, 0.75);
  receive({ kind: "response", request_id: last.request_id, ok: false, error: "Rejected" });
  await Promise.resolve();
  assert.equal(painted.at(-1), 0.25);
  assert.deepEqual(errors, ["Rejected"]);
});

test("canonical automation survives late responses and ignores foreign messages", async () => {
  channel.edit(0.3);
  const { request_id } = tick();
  const event = { kind: "parameter_changed", parameter_index: 13, value: 0.6 };
  receive(event);
  receive({ ...event, value: 0.9 }, "https://foreign.test");
  receive({ kind: "response", request_id, ok: true, result: { value: 0.3 } });
  await Promise.resolve();
  assert.equal(painted.at(-1), 0.6);
});

test("program changes cancel unsent edits and invalidate old responses", async () => {
  channel.edit(0.1);
  const { request_id } = tick();
  channel.edit(0.15);
  channel.retire();
  channel.accept(0.8);
  receive({ kind: "response", request_id, ok: true, result: { value: 0.1 } });
  await Promise.resolve();
  assert.equal(painted.at(-1), 0.8);
  assert.equal(tick(), undefined);
});

test("pad edges survive a sub-frame tap and a late host acknowledgement", async () => {
  channel.immediate(1);
  const press = messages.shift();
  assert.equal(press.params.value, 1);
  channel.immediate(0);
  assert.equal(painted.at(-1), 0);
  receive({ kind: "response", request_id: press.request_id, ok: true, result: { value: 1 } });
  await Promise.resolve();
  const release = messages.shift();
  assert.equal(release.params.value, 0);
  receive({ kind: "response", request_id: release.request_id, ok: true, result: { value: 0 } });
  await Promise.resolve();
  assert.equal(painted.at(-1), 0);
  assert.equal(tick(), undefined);
});

test("Computune follows both startup passes, manual scans, a stopped voice and patch restoration", async () => {
  const { bindComputune } = await import("../../package/web/computune.js");
  function lamp() {
    const flags = new Set();
    const toggle = (flag, active) => active ? flags.add(flag) : flags.delete(flag);
    return { flags, toggleAttribute: toggle, classList: { toggle } };
  }
  const button = { ...lamp(), dataset: {}, parentElement: lamp() };
  const module = {};
  const keys = { children: Array.from({ length: 8 }, (_, i) => ({ ...lamp(), value: i + 1 })) };
  const heading = { textContent: "PATCH NUMBER" };
  globalThis.document = { querySelector: id => id === "#keys" ? keys : heading };
  const bindings = bindComputune(new Map([["computune", button], ["tuning-progress", module]]),
    new Map([["computune", 127]]), assert.fail);
  const update = bindings.get("tuning-progress").accept;
  for (let step = 1; step <= 48; ++step) {
    update(step);
    const core = (step - 1) % 16;
    assert.equal(module.textContent, "ABCDEFGH"[core >> 1] + (core % 2 + 1));
    assert.equal(button.disabled, true);
    assert.equal(button.flags.has("lit"), core % 4 < 2);
    assert.deepEqual(keys.children.filter(key => key.flags.has("data-scanning")).map(key => key.value),
      [1 + core % 8]);
  }
  update(62);
  assert.equal(module.textContent, "G2");
  assert.equal(button.disabled, false);
  assert.ok(button.parentElement.flags.has("fault"));
  update(0);
  assert.equal(heading.textContent, "PATCH NUMBER");
  assert.ok(!keys.inert && keys.children.every(key => !key.flags.size));
  button.onclick();
  const press = messages.shift();
  assert.deepEqual(press.params, { parameter_index: 127, value: 1 });
  receive({ kind: "response", request_id: press.request_id, ok: true, result: { value: 0 } });
  await Promise.resolve();
  assert.equal(tick(), undefined);
});
