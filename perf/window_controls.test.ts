import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0284 WindowControls: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0284" } });
  await measure(app, "0284 WindowControls mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0284 WINDOWCONTROLS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
