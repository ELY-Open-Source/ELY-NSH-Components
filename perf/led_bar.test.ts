import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0322 LedBar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0322" } });
  await measure(app, "0322 LedBar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
