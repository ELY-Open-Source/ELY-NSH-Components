import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2084 BossHealthBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2084" } });
  await measure(app, "2084 BossHealthBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2084 BOSSHEALTHBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
