import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0371 SectorHeatmap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0371" } });
  await measure(app, "0371 SectorHeatmap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0371 SECTORHEATMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
