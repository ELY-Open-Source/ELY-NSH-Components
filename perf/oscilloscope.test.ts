import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0344 Oscilloscope: runs the trace and switches waves", async () => {
  const app = await open("../App.tsx", { storage: { page: "0344" } });
  await app.press("0344 OSCILLOSCOPE");
  await measure(app, "0344 Oscilloscope trace", async () => {
    for (const wave of ["SQUARE", "SAW", "SINE"]) {
      await app.press(wave);
      await app.wait(1000);
    }
  });
}, 60_000);
