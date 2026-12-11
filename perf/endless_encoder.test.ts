import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0302 EndlessEncoder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0302" } });
  await measure(app, "0302 EndlessEncoder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0302 ENDLESSENCODER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
