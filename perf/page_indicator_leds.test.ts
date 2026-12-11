import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0359 PageIndicatorLeds: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0359" } });
  await measure(app, "0359 PageIndicatorLeds mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0359 PAGEINDICATORLEDS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
