import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1982 QualitySelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1982" } });
  await measure(app, "1982 QualitySelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1982 QUALITYSELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
