import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1707 Supercharge: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1707" } });
  await measure(app, "1707 Supercharge theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
