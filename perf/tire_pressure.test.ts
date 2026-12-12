import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1620 TirePressure: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1620" } });
  await measure(app, "1620 TirePressure theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
