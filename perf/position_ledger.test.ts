import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2360 PositionLedger: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2360" } });
  await measure(app, "2360 PositionLedger mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2360 POSITIONLEDGER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
