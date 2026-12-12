import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1636 RouteOverview: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1636" } });
  await measure(app, "1636 RouteOverview theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
