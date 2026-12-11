import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0814 KpiWallboard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0814" } });
  await measure(app, "0814 KpiWallboard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0814 KPIWALLBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
