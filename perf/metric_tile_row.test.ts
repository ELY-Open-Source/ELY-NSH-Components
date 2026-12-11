import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1067 MetricTileRow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1067" } });
  await measure(app, "1067 MetricTileRow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1067 METRICTILEROW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
