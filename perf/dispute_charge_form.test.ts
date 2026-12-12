import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0530 DisputeChargeForm: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0530" } });
  await measure(app, "0530 DisputeChargeForm theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
