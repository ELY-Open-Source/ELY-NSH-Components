import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2353 FireSuppression: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2353" } });
  await measure(app, "2353 FireSuppression mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2353 FIRESUPPRESSION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
