import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1750 LineStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1750" } });
  await measure(app, "1750 LineStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1750 LINESTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
