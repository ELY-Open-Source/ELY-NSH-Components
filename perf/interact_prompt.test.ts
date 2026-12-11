import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2088 InteractPrompt: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2088" } });
  await measure(app, "2088 InteractPrompt mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2088 INTERACTPROMPT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
