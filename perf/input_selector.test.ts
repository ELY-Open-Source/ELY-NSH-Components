import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1331 InputSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1331" } });
  await measure(app, "1331 InputSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1331 INPUTSELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
