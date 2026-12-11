import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2434 KpiTicker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2434" } });
  await measure(app, "2434 KpiTicker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2434 KPITICKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
