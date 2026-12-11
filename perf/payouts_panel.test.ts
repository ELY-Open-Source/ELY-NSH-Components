import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0700 PayoutsPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0700" } });
  await measure(app, "0700 PayoutsPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0700 PAYOUTSPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
