import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0554 IncomeVerificationUpload: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0554" } });
  await measure(app, "0554 IncomeVerificationUpload theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
