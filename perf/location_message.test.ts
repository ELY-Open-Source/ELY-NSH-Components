import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1851 LocationMessage: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1851" } });
  await measure(app, "1851 LocationMessage theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
