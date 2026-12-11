import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1337 WaveformZoom: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1337" } });
  await measure(app, "1337 WaveformZoom mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1337 WAVEFORMZOOM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
