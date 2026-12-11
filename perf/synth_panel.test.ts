import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1311 SynthPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1311" } });
  await measure(app, "1311 SynthPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1311 SYNTHPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
