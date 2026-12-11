import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2135 LoadoutSelect: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2135" } });
  await measure(app, "2135 LoadoutSelect mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2135 LOADOUTSELECT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
