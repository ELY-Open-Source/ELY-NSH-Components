import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2578 PromptVariables: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2578" } });
  await measure(app, "2578 PromptVariables mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2578 PROMPTVARIABLES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
