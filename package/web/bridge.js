const protocol = "rackforge.plugin.web@1";
const pending = new Map();
const origin = location.origin;
let serial = 0;

function send(message) {
  parent.postMessage({ protocol, ...message }, origin);
}

export function request(method, params = {}) {
  const request_id = "rf8-" + ++serial;
  return new Promise((resolve, reject) => {
    const timeout = setTimeout(() => {
      pending.delete(request_id);
      reject(new Error("RackForge timed out"));
    }, 5000);
    pending.set(request_id, { resolve, reject, timeout });
    send({ kind: "request", method, params, request_id });
  });
}

export function connect(context, changed) {
  window.addEventListener("message", ({ source, origin: sender, data }) => {
    if (source !== parent || sender !== origin || data?.protocol !== protocol) return;
    if (data.kind === "context") context(data);
    if (data.kind === "parameter_changed") changed(data.parameter_index, data.value);
    if (data.kind !== "response") return;
    const job = pending.get(data.request_id);
    if (!job) return;
    pending.delete(data.request_id);
    clearTimeout(job.timeout);
    if (data.ok) job.resolve(data.result);
    else job.reject(new Error(data.error?.message ?? data.error ?? "Host error"));
  });
  send({ kind: "ready" });
}

// Keep only the latest unsent gesture per control. A new program retires the old queue.
export function parameterChannel(index, paint, error) {
  let canonical, queued, frame, urgent = false, waiting = false, generation = 0, updates = 0;
  function accept(value) {
    if (!Number.isFinite(value)) return;
    updates++;
    canonical = value;
    if (queued === undefined && !waiting) paint(value);
  }
  async function flush() {
    frame = undefined;
    if (waiting || queued === undefined) return;
    urgent = false;
    waiting = true;
    const value = queued, revision = generation, before = updates;
    queued = undefined;
    try {
      const result = await request("plugin.set_parameter", { parameter_index: index, value });
      if (generation === revision && updates === before) canonical = result?.value ?? value;
    } catch (failure) {
      if (generation === revision) error(failure);
    } finally {
      if (generation === revision) {
        waiting = false;
        if (queued === undefined) paint(canonical);
        else if (urgent) flush();
        else frame = requestAnimationFrame(flush);
      }
    }
  }
  return {
    accept,
    retire() {
      generation++;
      cancelAnimationFrame(frame);
      urgent = false;
      frame = queued = undefined;
      waiting = false;
    },
    immediate(value) {
      cancelAnimationFrame(frame);
      paint(value);
      queued = value;
      urgent = true;
      flush();
    },
    edit(value) {
      paint(value);
      queued = value;
      if (!waiting && frame === undefined) frame = requestAnimationFrame(flush);
    },
  };
}
