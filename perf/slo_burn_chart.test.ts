import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1211 SloBurnChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1211" } });
  await measure(app, "1211 SloBurnChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1211 SLOBURNCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
