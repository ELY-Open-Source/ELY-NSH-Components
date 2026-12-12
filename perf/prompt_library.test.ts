import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2577 PromptLibrary: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2577" } });
  await measure(app, "2577 PromptLibrary theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
