import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1572 FilterLife: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1572" } });
  await measure(app, "1572 FilterLife mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1572 FILTERLIFE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
