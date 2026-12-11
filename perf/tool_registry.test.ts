import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2565 ToolRegistry: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2565" } });
  await measure(app, "2565 ToolRegistry mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2565 TOOLREGISTRY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
