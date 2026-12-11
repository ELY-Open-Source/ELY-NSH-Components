import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1377 EqualizerPresets: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1377" } });
  await measure(app, "1377 EqualizerPresets mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1377 EQUALIZERPRESETS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
