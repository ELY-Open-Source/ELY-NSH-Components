import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0319 LcdReadout: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0319" } });
  await measure(app, "0319 LcdReadout mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0319 LCDREADOUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
