import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0543 ChargebackCase: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0543" } });
  await measure(app, "0543 ChargebackCase mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0543 CHARGEBACKCASE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
