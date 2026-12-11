import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1925 VideoToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1925" } });
  await measure(app, "1925 VideoToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1925 VIDEOTOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
