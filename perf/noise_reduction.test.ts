import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1422 NoiseReduction: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1422" } });
  await measure(app, "1422 NoiseReduction mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1422 NOISEREDUCTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
