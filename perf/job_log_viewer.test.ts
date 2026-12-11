import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1180 JobLogViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1180" } });
  await measure(app, "1180 JobLogViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1180 JOBLOGVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
