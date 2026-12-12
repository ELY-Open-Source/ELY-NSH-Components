import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2233 WipTracker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2233" } });
  await measure(app, "2233 WipTracker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
