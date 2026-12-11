import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0230 ChartTooltip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0230" } });
  await measure(app, "0230 ChartTooltip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0230 CHARTTOOLTIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
