import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1080 FunnelPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1080" } });
  await measure(app, "1080 FunnelPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1080 FUNNELPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
