import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1248 RegionSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1248" } });
  await measure(app, "1248 RegionSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1248 REGIONSELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
