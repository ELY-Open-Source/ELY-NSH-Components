import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1931 CallQuality: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1931" } });
  await measure(app, "1931 CallQuality mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1931 CALLQUALITY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
