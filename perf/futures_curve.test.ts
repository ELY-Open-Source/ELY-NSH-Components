import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0374 FuturesCurve: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0374" } });
  await measure(app, "0374 FuturesCurve mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0374 FUTURESCURVE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
