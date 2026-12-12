import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1723 InsuranceInfo: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1723" } });
  await measure(app, "1723 InsuranceInfo theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
