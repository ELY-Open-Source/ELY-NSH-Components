import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1409 LutBrowser: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1409" } });
  await measure(app, "1409 LutBrowser theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
