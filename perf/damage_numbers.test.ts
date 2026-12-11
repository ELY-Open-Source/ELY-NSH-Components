import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2079 DamageNumbers: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2079" } });
  await measure(app, "2079 DamageNumbers mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2079 DAMAGENUMBERS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
