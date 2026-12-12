import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1206 AlertRuleEditor: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1206" } });
  await measure(app, "1206 AlertRuleEditor theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
