import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1217 ResponseViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1217" } });
  await measure(app, "1217 ResponseViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1217 RESPONSEVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
