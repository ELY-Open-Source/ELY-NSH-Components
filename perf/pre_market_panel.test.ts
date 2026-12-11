import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0379 PreMarketPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0379" } });
  await measure(app, "0379 PreMarketPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0379 PREMARKETPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
