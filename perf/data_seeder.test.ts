import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1234 DataSeeder: mounts and switches themes", async () => {
  const app = await open("../App.tsx");
  await measure(app, "1234 DataSeeder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1234 DATASEEDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
