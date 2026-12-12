import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1692 ChargeLimitSlider: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1692" } });
  await measure(app, "1692 ChargeLimitSlider theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
