import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1971 Paywall: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1971" } });
  await measure(app, "1971 Paywall mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1971 PAYWALL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
