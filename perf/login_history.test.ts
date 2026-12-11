import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0580 LoginHistory: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0580" } });
  await measure(app, "0580 LoginHistory mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0580 LOGINHISTORY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
