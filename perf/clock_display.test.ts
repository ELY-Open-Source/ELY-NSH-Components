import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0329 ClockDisplay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0329" } });
  await measure(app, "0329 ClockDisplay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0329 CLOCKDISPLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
