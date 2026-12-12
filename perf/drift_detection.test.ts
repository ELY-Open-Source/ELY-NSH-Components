import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2638 DriftDetection: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2638" } });
  await measure(app, "2638 DriftDetection theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
