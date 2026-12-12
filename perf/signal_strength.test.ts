import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1602 SignalStrength: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1602" } });
  await measure(app, "1602 SignalStrength theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
