import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0310 XYPad: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0310" } });
  await measure(app, "0310 XYPad mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0310 XYPAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
