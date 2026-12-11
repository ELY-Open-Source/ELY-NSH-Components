import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2035 TipJar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2035" } });
  await measure(app, "2035 TipJar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2035 TIPJAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
