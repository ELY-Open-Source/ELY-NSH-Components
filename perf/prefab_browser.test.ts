import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2172 PrefabBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2172" } });
  await measure(app, "2172 PrefabBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2172 PREFABBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
