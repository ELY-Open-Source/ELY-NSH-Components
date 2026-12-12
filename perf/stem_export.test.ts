import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1381 StemExport: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1381" } });
  await measure(app, "1381 StemExport theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
