import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2528 PromptComposer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2528" } });
  await measure(app, "2528 PromptComposer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2528 PROMPTCOMPOSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
