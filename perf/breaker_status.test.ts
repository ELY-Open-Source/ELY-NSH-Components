import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2301 BreakerStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2301" } });
  await measure(app, "2301 BreakerStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2301 BREAKERSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
