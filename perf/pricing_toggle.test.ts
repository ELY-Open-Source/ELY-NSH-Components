import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2050 PricingToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2050" } });
  await measure(app, "2050 PricingToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2050 PRICINGTOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
