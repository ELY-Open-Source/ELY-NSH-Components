import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1691 ChargeStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1691" } });
  await measure(app, "1691 ChargeStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1691 CHARGESTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
