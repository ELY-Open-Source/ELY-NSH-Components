import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1692 ChargeLimitSlider: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1692" } });
  await measure(app, "1692 ChargeLimitSlider mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1692 CHARGELIMITSLIDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
