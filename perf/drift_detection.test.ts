import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2638 DriftDetection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2638" } });
  await measure(app, "2638 DriftDetection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2638 DRIFTDETECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
