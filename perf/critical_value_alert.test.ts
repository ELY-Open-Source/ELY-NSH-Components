import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0879 CriticalValueAlert: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0879" } });
  await measure(app, "0879 CriticalValueAlert mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0879 CRITICALVALUEALERT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
