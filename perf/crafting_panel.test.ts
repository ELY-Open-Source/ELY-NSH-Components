import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2115 CraftingPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2115" } });
  await measure(app, "2115 CraftingPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2115 CRAFTINGPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
