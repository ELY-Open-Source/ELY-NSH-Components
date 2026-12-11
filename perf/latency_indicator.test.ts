import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1333 LatencyIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1333" } });
  await measure(app, "1333 LatencyIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1333 LATENCYINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
