import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1663 VideoAppGrid: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1663" } });
  await measure(app, "1663 VideoAppGrid theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
