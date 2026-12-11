import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1318 PresetBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1318" } });
  await measure(app, "1318 PresetBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1318 PRESETBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
