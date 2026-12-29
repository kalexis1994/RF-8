// Keep the parameter bindings alive across page changes, including host automation.
export function bindSections(panel) {
  const tabs = [...panel.querySelectorAll('[role="tab"]')];
  const pages = tabs.map(tab => panel.querySelector("#" + tab.getAttribute("aria-controls")));
  function activate(index) {
    if (tabs[index].getAttribute("aria-selected") === "true") return;
    panel.dispatchEvent(new Event("sectionchange"));
    tabs.forEach((tab, position) => {
      const selected = position === index;
      tab.setAttribute("aria-selected", String(selected));
      tab.tabIndex = selected ? 0 : -1;
      pages[position].hidden = !selected;
    });
  }
  tabs.forEach((tab, index) => {
    tab.onclick = () => activate(index);
    tab.onkeydown = event => {
      const count = tabs.length;
      const destinations = { ArrowLeft: (index + count - 1) % count,
        ArrowRight: (index + 1) % count, Home: 0, End: count - 1 };
      if (!Object.hasOwn(destinations, event.key)) return;
      event.preventDefault();
      const next = destinations[event.key];
      activate(next);
      tabs[next].focus({ preventScroll: true });
    };
  });
}
