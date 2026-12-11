import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2387 OutageReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2387" } });
  await measure(app, "2387 OutageReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2387 OUTAGEREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
