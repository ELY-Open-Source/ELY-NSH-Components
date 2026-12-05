import { expect, open, test } from "nsh/test";

test("opens the gate with its knobs, scopes and faders", async () => {
  const app = await open("./App.tsx");
  expect(app.shows("id:gate")).toBe(true);
  for (const label of ["GAIN", "STEP", "CUTOFF", "SINE", "HARMONIC", "SEND", "LEVEL", "MASTER"]) {
    expect(app.shows(`label:${label}`)).toBe(true);
  }
  expect(app.count("role:image")).toBe(2);
});

test("a fader's cap follows the finger one to one", async () => {
  const app = await open("./tests/fader.tsx");
  await app.drag("label:F", { x: 0, y: -40 });
  await app.waitFor("text:65");
});

test("a fader stops at its top and steps with keys", async () => {
  const app = await open("./tests/fader.tsx", { platform: "macos" });
  await app.drag("label:F", { x: 0, y: -400 });
  await app.waitFor("text:100");
  await app.keyboard.press("tab");
  await app.keyboard.press("pagedown");
  await app.waitFor("text:90");
});

test("a knob dragged up settles on the detent it reached", async () => {
  const app = await open("./tests/knob.tsx");
  await app.drag("label:K", { x: 0, y: -48 });
  await app.waitFor("text:60");
});

test("a knob dragged down past its end stops at the minimum", async () => {
  const app = await open("./tests/knob.tsx");
  await app.drag("label:K", { x: 0, y: 400 });
  await app.waitFor("text:0");
});

test("decimal steps reach the app exactly and max stays reachable off the grid", async () => {
  const app = await open("./tests/knob-ranges.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  for (let i = 0; i < 3; i++) await app.keyboard.press("up");
  await app.waitFor("text:t=0.3");
  await app.keyboard.press("tab");
  await app.keyboard.press("end");
  await app.waitFor("text:s=6");
});

test("arrow keys step a focused knob", async () => {
  const app = await open("./tests/knob.tsx", { platform: "macos" });
  await app.keyboard.press("tab");
  await app.keyboard.press("up");
  await app.waitFor("text:50");
  await app.keyboard.press("end");
  await app.waitFor("text:100");
});
