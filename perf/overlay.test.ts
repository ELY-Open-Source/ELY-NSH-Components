import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0198 Overlay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0198" } });
  await measure(app, "0198 Overlay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0198 OVERLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
