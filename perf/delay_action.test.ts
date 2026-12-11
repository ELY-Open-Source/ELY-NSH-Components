import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1585 DelayAction: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1585" } });
  await measure(app, "1585 DelayAction mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1585 DELAYACTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
