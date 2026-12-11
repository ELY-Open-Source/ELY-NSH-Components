import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0692 PackingSlip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0692" } });
  await measure(app, "0692 PackingSlip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0692 PACKINGSLIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
