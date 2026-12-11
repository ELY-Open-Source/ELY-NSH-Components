import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1677 CarWindowControls: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1677" } });
  await measure(app, "1677 CarWindowControls mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1677 CARWINDOWCONTROLS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
