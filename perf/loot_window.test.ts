import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2116 LootWindow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2116" } });
  await measure(app, "2116 LootWindow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2116 LOOTWINDOW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
