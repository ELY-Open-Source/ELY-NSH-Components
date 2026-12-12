import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1546 ArmDisarm: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1546" } });
  await measure(app, "1546 ArmDisarm theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
