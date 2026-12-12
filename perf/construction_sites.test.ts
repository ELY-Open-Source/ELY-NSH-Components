import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2449 ConstructionSites: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2449" } });
  await measure(app, "2449 ConstructionSites theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
