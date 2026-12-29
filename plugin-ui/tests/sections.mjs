import test from "node:test";
import assert from "node:assert/strict";
import { bindSections } from "../../package/web/sections.js";

test("tabs keep the same pages and signal gesture release only when leaving a page", () => {
  const panel = new EventTarget();
  const pages = new Map();
  const tabs = ["filter", "keyboard", "extended"].map((id, index) => {
    const attributes = { "aria-controls": id, "aria-selected": String(index === 0) };
    pages.set("#" + id, { hidden: index !== 0 });
    return {
      getAttribute: key => attributes[key],
      setAttribute: (key, value) => { attributes[key] = value; },
      focus() { panel.focused = id; },
    };
  });
  panel.querySelectorAll = () => tabs;
  panel.querySelector = selector => pages.get(selector);
  let changes = 0;
  panel.addEventListener("sectionchange", () => changes++);
  bindSections(panel);
  tabs[1].onclick();
  tabs[1].onclick();
  assert.equal(changes, 1);
  const press = (index, key) => tabs[index].onkeydown({ key, preventDefault() {} });
  press(1, "End");
  assert.equal(panel.focused, "extended");
  press(2, "ArrowRight");
  assert.equal(panel.focused, "filter");
  press(0, "ArrowLeft");
  assert.deepEqual(tabs.map(tab => tab.tabIndex), [-1, -1, 0]);
  press(2, "Home");
  assert.equal(panel.focused, "filter");
  assert.deepEqual([...pages.values()].map(page => page.hidden), [false, true, true]);
  assert.equal(changes, 5);
});
