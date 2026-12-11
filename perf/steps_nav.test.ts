import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0172 StepsNav: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0172" } });
  await measure(app, "0172 StepsNav mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0172 STEPSNAV");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
