import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2352 WarrantyTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2352" } });
  await measure(app, "2352 WarrantyTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2352 WARRANTYTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
