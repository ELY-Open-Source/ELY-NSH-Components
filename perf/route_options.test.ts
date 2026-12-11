import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1637 RouteOptions: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1637" } });
  await measure(app, "1637 RouteOptions mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1637 ROUTEOPTIONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
