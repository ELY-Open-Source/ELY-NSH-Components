import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1802 CancellationPolicy: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1802" } });
  await measure(app, "1802 CancellationPolicy theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
