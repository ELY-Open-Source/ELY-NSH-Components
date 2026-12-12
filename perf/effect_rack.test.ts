import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1349 EffectRack: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1349" } });
  await measure(app, "1349 EffectRack theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
