import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2241 LineBalancing: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2241" } });
  await measure(app, "2241 LineBalancing theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
