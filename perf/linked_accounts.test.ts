import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1950 LinkedAccounts: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1950" } });
  await measure(app, "1950 LinkedAccounts mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1950 LINKEDACCOUNTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
