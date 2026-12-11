import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2326 WindRose: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2326" } });
  await measure(app, "2326 WindRose mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2326 WINDROSE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
