import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1315 ModMatrix: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1315" } });
  await measure(app, "1315 ModMatrix mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1315 MODMATRIX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
