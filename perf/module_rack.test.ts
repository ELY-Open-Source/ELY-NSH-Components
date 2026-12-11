import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0354 ModuleRack: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0354" } });
  await measure(app, "0354 ModuleRack mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0354 MODULERACK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
