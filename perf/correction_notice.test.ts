import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1973 CorrectionNotice: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1973" } });
  await measure(app, "1973 CorrectionNotice theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
