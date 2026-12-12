import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1611 ResetDevice: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1611" } });
  await measure(app, "1611 ResetDevice theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
