import { actuator_y, manual_key_position, panel_value, travel_fraction } from "./app.js";

// Coordinates use the faceplate's own SVG units. Dials respond to relative
// motion so taking hold never jumps a detent or changes tuning.
export function bindGesture(lane, input, parameter, edit) {
  const { id, kind: { minimum, maximum, step } } = parameter;
  const art = lane.querySelector("svg");
  const dial = lane.classList.contains("dial");
  const stepped = lane.classList.contains("steps");
  const positions = lane.dataset.positions;
  const manual = id === "pulse-width";
  const detents = dial && maximum - minimum === 3;
  let gesture;

  function setPosition(fraction) {
    const value = panel_value(id, fraction, minimum, maximum, step);
    edit(Number(value.toFixed(6)));
  }
  input.oninput = () => {
    if (positions) edit(Number(positions[input.valueAsNumber]));
    else if (manual) setPosition(manual_key_position(Number(input.dataset.code), input.valueAsNumber, step));
    else edit(input.valueAsNumber);
  };

  function move(event) {
    if (event.pointerId !== gesture?.pointer) return;
    const { bounds, start, initial, offset } = gesture;
    const y = 304 * (event.clientY - bounds.top) / bounds.height;
    if (positions) {
      const slot = y < 144 ? 2 : y > 186 ? 0 : 1;
      if (slot !== input.valueAsNumber) edit(Number(positions[slot]));
    } else if (dial) {
      const distance = detents ? 96 : 165;
      setPosition(initial + (start - event.clientY) / (distance * (gesture.fine ? 6 : 1)));
    } else {
      setPosition(travel_fraction(y - offset, stepped));
    }
  }

  input.onpointerdown = event => {
    if (gesture || event.button !== 0) return;
    event.preventDefault();
    input.focus({ preventScroll: true });
    input.setPointerCapture(event.pointerId);
    const bounds = art.getBoundingClientRect();
    const initial = Number(input.dataset.fraction);
    const x = (event.clientX - bounds.left - bounds.width / 2) * 304 / bounds.height;
    const y = (event.clientY - bounds.top) * 304 / bounds.height;
    const delta = y - actuator_y(initial, stepped);
    const onCap = Math.abs(delta) <= (stepped ? 22 : 16);
    gesture = { bounds, initial, start: event.clientY, fine: event.shiftKey,
      offset: onCap ? delta : 0, pointer: event.pointerId };
    lane.classList.add("dragging");
    if (detents && y < 151 && Math.hypot(x, 165 - y) > 42) {
      const angle = Math.atan2(x, 165 - y) * 180 / Math.PI;
      gesture.initial = Math.min(3, Math.max(0, Math.round((angle + 60) / 40))) / 3;
      setPosition(gesture.initial);
    } else if (positions || (!dial && !onCap)) move(event);
  };
  input.onpointermove = move;
  function release() {
    if (gesture && input.hasPointerCapture(gesture.pointer)) input.releasePointerCapture(gesture.pointer);
    gesture = undefined;
    lane.classList.remove("dragging");
  }
  lane.closest("#voice").addEventListener("sectionchange", release);
  input.onlostpointercapture = input.onpointercancel = input.onpointerup = event => {
    if (gesture?.pointer === event.pointerId) release();
  };
}
