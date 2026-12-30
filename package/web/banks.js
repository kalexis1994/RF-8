// Map stable IDs, regardless of the host's display order or installed user slots.
const expansions = ["radio", "screen", "workshop", "modern"];

export function patchIndex(id) {
  const sheet = /^jp-([1-8])([1-8])$/.exec(id);
  if (sheet) return (Number(sheet[1]) - 1) * 8 + Number(sheet[2]) - 1;
  const extra = /^([a-z]+)-0([1-8])$/.exec(id);
  if (!extra) return -1;
  const bank = expansions.indexOf(extra[1]);
  return bank < 0 ? -1 : 64 + bank * 8 + Number(extra[2]) - 1;
}

export function patchAddress(index) {
  if (!Number.isInteger(index) || index < 0 || index >= 64 + expansions.length * 8) return "--";
  const row = Math.floor(index / 8);
  const bank = row < 8 ? String(row + 1) : String.fromCharCode(65 + row - 8);
  return bank + String(index % 8 + 1);
}

export function programGroups(sounds, banks, partsOnly = false) {
  const groups = new Map();
  for (const sound of sounds) {
    const index = patchIndex(sound.id);
    if (partsOnly && index < 0) continue;
    if (!groups.has(sound.bank)) {
      const group = document.createElement("optgroup");
      group.label = banks.find(bank => bank.id === sound.bank)?.name ?? sound.bank ?? "Programs";
      groups.set(sound.bank, group);
    }
    groups.get(sound.bank).append(new Option(sound.name, partsOnly ? index : sound.id));
  }
  return [...groups.values()];
}
