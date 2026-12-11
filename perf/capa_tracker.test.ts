import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2248 CapaTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2248" } });
  await measure(app, "2248 CapaTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2248 CAPATRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
