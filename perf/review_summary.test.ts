import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0599 ReviewSummary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0599" } });
  await measure(app, "0599 ReviewSummary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0599 REVIEWSUMMARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
