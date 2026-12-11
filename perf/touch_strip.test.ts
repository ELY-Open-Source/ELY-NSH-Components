import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0309 TouchStrip: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0309" } });
  await measure(app, "0309 TouchStrip mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0309 TOUCHSTRIP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
