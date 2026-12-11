import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1387 VideoTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1387" } });
  await measure(app, "1387 VideoTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1387 VIDEOTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
