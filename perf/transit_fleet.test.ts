import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2477 TransitFleet: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2477" } });
  await measure(app, "2477 TransitFleet mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2477 TRANSITFLEET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
