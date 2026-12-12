import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1061 SampleDataPrompt: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1061" } });
  await measure(app, "1061 SampleDataPrompt theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
