import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1636 RouteOverview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1636" } });
  await measure(app, "1636 RouteOverview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1636 ROUTEOVERVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
