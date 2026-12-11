import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1723 InsuranceInfo: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1723" } });
  await measure(app, "1723 InsuranceInfo mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1723 INSURANCEINFO");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
