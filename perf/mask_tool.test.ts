import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1414 MaskTool: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1414" } });
  await measure(app, "1414 MaskTool mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1414 MASKTOOL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
