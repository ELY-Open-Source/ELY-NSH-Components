import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1842 CarbonOffset: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1842" } });
  await measure(app, "1842 CarbonOffset mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1842 CARBONOFFSET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
