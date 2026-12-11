import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0360 ModeSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0360" } });
  await measure(app, "0360 ModeSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0360 MODESELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
