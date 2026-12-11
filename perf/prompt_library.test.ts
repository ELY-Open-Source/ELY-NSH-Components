import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2577 PromptLibrary: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2577" } });
  await measure(app, "2577 PromptLibrary mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2577 PROMPTLIBRARY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
