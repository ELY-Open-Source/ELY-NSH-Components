import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0915 BloodPressureLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0915" } });
  await measure(app, "0915 BloodPressureLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0915 BLOODPRESSURELOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
