import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1411 WaveformScope: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1411" } });
  await measure(app, "1411 WaveformScope mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1411 WAVEFORMSCOPE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
