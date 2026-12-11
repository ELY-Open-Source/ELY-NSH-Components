import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0763 RouteOptimizer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0763" } });
  await measure(app, "0763 RouteOptimizer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0763 ROUTEOPTIMIZER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
