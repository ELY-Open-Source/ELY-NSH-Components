import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0287 DockLayout: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0287" } });
  await measure(app, "0287 DockLayout mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0287 DOCKLAYOUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
