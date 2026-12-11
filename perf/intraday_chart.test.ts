import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0368 IntradayChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0368" } });
  await measure(app, "0368 IntradayChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0368 INTRADAYCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
