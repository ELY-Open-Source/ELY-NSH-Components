import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2637 QualityMonitor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2637" } });
  await measure(app, "2637 QualityMonitor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2637 QUALITYMONITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
