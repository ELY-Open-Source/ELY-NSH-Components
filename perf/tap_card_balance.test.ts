import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1758 TapCardBalance: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1758" } });
  await measure(app, "1758 TapCardBalance mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1758 TAPCARDBALANCE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
