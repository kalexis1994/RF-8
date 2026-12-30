import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { patchIndex, patchAddress } from "../../package/web/banks.js";

const metadata = file => JSON.parse(readFileSync(new URL("../../package/metadata/" + file, import.meta.url)));

test("PLAY part selectors and SMALL agree even if the host sorts programs by name", () => {
  const { presets } = metadata("presets.json");
  const { items } = metadata("small.json").programs;
  for (const { id, order, name } of presets.reverse()) {
    assert.equal(patchIndex(id), order);
    const card = items.find(item => item.program === id);
    assert.equal(patchAddress(order), card.address ?? name.slice(0, 2));
  }
  for (const id of ["custom.user-01", "jp-10", "jp-89", "radio-00", "screen-09", "workshop-1", "modern-09"]) {
    assert.equal(patchIndex(id), -1);
  }
  assert.equal(patchIndex("modern-03"), 90);
  assert.equal(patchAddress(90), "D3");
  assert.equal(patchAddress(presets.length), "--");
  assert.equal(patchAddress(-1), "--");
});
