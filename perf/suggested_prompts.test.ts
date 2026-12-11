import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2541 SuggestedPrompts: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2541" } });
  await measure(app, "2541 SuggestedPrompts mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2541 SUGGESTEDPROMPTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
