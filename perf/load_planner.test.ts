import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0761 LoadPlanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0761" } });
  await measure(app, "0761 LoadPlanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0761 LOADPLANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
