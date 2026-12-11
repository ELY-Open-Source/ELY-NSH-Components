import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1823 ShareLocation: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1823" } });
  await measure(app, "1823 ShareLocation mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1823 SHARELOCATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
