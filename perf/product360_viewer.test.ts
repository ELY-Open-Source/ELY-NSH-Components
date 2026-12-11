import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0605 Product360Viewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0605" } });
  await measure(app, "0605 Product360Viewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0605 PRODUCT360VIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
