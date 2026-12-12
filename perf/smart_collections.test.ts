import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1432 SmartCollections: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1432" } });
  await measure(app, "1432 SmartCollections theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
