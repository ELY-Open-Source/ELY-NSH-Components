import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1061 SampleDataPrompt: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1061" } });
  await measure(app, "1061 SampleDataPrompt mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1061 SAMPLEDATAPROMPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
