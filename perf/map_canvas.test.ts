import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1805 MapCanvas: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1805" } });
  await measure(app, "1805 MapCanvas mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1805 MAPCANVAS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
