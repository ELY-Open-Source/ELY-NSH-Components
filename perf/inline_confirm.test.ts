import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0197 InlineConfirm: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0197" } });
  await measure(app, "0197 InlineConfirm theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
