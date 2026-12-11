import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1269 AiCompletionGhost: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1269" } });
  await measure(app, "1269 AiCompletionGhost mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1269 AICOMPLETIONGHOST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
