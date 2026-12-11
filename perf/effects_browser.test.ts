import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1420 EffectsBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1420" } });
  await measure(app, "1420 EffectsBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1420 EFFECTSBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
