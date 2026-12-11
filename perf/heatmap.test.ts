import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0219 Heatmap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0219" } });
  await measure(app, "0219 Heatmap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0219 HEATMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
