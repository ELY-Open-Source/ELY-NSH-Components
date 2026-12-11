import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0159 DiffViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0159" } });
  await measure(app, "0159 DiffViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0159 DIFFVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
