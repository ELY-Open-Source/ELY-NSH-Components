import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1254 EditorTabs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1254" } });
  await measure(app, "1254 EditorTabs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1254 EDITORTABS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
