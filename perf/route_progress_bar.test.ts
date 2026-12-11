import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0796 RouteProgressBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0796" } });
  await measure(app, "0796 RouteProgressBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0796 ROUTEPROGRESSBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
