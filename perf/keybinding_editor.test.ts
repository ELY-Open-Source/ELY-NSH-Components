import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1272 KeybindingEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1272" } });
  await measure(app, "1272 KeybindingEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1272 KEYBINDINGEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
