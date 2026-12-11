import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1426 MediaGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1426" } });
  await measure(app, "1426 MediaGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1426 MEDIAGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
