import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1458 LensSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1458" } });
  await measure(app, "1458 LensSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1458 LENSSELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
