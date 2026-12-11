import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1033 CompletionFunnel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1033" } });
  await measure(app, "1033 CompletionFunnel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1033 COMPLETIONFUNNEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
