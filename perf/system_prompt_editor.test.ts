import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2543 SystemPromptEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2543" } });
  await measure(app, "2543 SystemPromptEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2543 SYSTEMPROMPTEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
