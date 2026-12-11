import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1520 HomeOverview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1520" } });
  await measure(app, "1520 HomeOverview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1520 HOMEOVERVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
