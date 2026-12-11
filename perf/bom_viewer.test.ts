import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2231 BomViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2231" } });
  await measure(app, "2231 BomViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2231 BOMVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
