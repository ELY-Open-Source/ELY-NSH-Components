import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1277 AutomationLane: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1277" } });
  await measure(app, "1277 AutomationLane theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
