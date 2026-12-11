import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0871 DischargeSummary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0871" } });
  await measure(app, "0871 DischargeSummary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0871 DISCHARGESUMMARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
