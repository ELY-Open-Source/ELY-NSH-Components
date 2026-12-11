import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0157 KpiStrip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0157" } });
  await measure(app, "0157 KpiStrip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0157 KPISTRIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
