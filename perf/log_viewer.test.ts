import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0161 LogViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0161" } });
  await measure(app, "0161 LogViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0161 LOGVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
