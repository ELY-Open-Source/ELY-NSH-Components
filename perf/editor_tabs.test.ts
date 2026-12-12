import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1254 EditorTabs: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1254" } });
  await measure(app, "1254 EditorTabs theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
