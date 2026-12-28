// Render one neutral test note per patch with the packaged audio component.
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import assert from "node:assert/strict";

const json = path => JSON.parse(readFileSync(path, "utf8"));
const { banks, presets } = json("package/metadata/presets.json");
const { version } = json("package/metadata/runtime.json");
const binary = new WebAssembly.Module(readFileSync("package/component.wasm"));
const sampleRate = 32000;
const frames = 256;
const samples = sampleRate * 2;
const releaseFrame = frames * 156;

function renderNote(id) {
  const synth = new WebAssembly.Instance(binary).exports;
  assert.equal(synth.rackforge_initialize(), 0);
  assert.equal(synth.rackforge_prepare(sampleRate, frames, 0, 1), 0);
  const bytes = Buffer.from(id);
  new Uint8Array(synth.memory.buffer, synth.rackforge_transfer_ptr(), bytes.length).set(bytes);
  assert.equal(synth.rackforge_load_preset(bytes.length), 0, id);
  const pcm = Buffer.alloc(samples * 2);
  let peak = 0;
  for (let offset = 0; offset < samples; offset += frames) {
    const event = offset === 0 || offset === releaseFrame;
    if (event) {
      const midi = new Uint8Array(synth.memory.buffer, synth.rackforge_midi_ptr(), 8);
      midi.set([0, 0, 0, 0, offset === 0 ? 144 : 128, 60, 96, 3]);
    }
    assert.equal(synth.rackforge_process(frames, 0, 1, Number(event), 0), 0);
    const block = new Float32Array(synth.memory.buffer, synth.rackforge_output_ptr(), frames);
    for (const [index, value] of block.entries()) {
      peak = Math.max(peak, Math.abs(value));
      const position = offset + index;
      const fade = Math.min(1, (samples - position - 1) / (0.05 * sampleRate));
      pcm.writeInt16LE(Math.round(value * fade * 32767), position * 2);
    }
  }
  assert.ok(peak > 0.001 && peak < 1, id);
  return pcm;
}

function wave(pcm) {
  const header = Buffer.alloc(44);
  header.write("RIFF", 0);
  header.writeUInt32LE(36 + pcm.length, 4);
  header.write("WAVEfmt ", 8);
  header.writeUInt32LE(16, 16);
  header.writeUInt16LE(1, 20);
  header.writeUInt16LE(1, 22);
  header.writeUInt32LE(sampleRate, 24);
  header.writeUInt32LE(sampleRate * 2, 28);
  header.writeUInt16LE(2, 32);
  header.writeUInt16LE(16, 34);
  header.write("data", 36);
  header.writeUInt32LE(pcm.length, 40);
  return Buffer.concat([header, pcm]).toString("base64");
}

const groups = banks.filter(bank => !["jp8", "user"].includes(bank.id)).map(bank => ({
  name: bank.name,
  sounds: presets.filter(preset => preset.bank === bank.id).map(({ id, name }) => {
    const address = name.slice(0, 2);
    name = name.slice(3);
    console.log(address, name);
    return { name, address, audio: wave(renderNote(id)) };
  }),
}));
const template = readFileSync("tools/sound_sets.html", "utf8");
const page = template.replaceAll("{{version}}", version)
  .replace("{{groups}}", () => JSON.stringify(groups).replaceAll("<", "\\u003c"));
mkdirSync("local/verification/panel", { recursive: true });
writeFileSync(`local/verification/panel/RF-8-${version}-sounds.html`, page);
