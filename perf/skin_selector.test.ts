import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2121 SkinSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2121" } });
  await measure(app, "2121 SkinSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2121 SKINSELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
