import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2196 LineOverview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2196" } });
  await measure(app, "2196 LineOverview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2196 LINEOVERVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
