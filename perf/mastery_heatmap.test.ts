import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1026 MasteryHeatmap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1026" } });
  await measure(app, "1026 MasteryHeatmap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1026 MASTERYHEATMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
