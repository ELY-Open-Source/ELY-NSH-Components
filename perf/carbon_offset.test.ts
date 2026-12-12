import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1842 CarbonOffset: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1842" } });
  await measure(app, "1842 CarbonOffset theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
