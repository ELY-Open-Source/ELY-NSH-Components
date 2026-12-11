import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0489 QuickActionsGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0489" } });
  await measure(app, "0489 QuickActionsGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0489 QUICKACTIONSGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
