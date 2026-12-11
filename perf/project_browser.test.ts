import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1291 ProjectBrowser: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1291" } });
  await measure(app, "1291 ProjectBrowser mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1291 PROJECTBROWSER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
