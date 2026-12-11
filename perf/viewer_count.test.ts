import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1489 ViewerCount: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1489" } });
  await measure(app, "1489 ViewerCount mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1489 VIEWERCOUNT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
