import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1653 MediaSourceSwitch: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1653" } });
  await measure(app, "1653 MediaSourceSwitch theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
