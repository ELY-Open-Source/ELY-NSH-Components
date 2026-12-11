import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2313 PmuWaveform: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2313" } });
  await measure(app, "2313 PmuWaveform mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2313 PMUWAVEFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
