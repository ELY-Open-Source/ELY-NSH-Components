import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1934 CallHistory: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1934" } });
  await measure(app, "1934 CallHistory mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1934 CALLHISTORY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
