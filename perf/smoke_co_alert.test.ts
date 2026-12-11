import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1549 SmokeCoAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1549" } });
  await measure(app, "1549 SmokeCoAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1549 SMOKECOALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
