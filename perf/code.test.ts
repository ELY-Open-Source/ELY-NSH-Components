import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0063 Code: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0063" } });
  await measure(app, "0063 Code theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
