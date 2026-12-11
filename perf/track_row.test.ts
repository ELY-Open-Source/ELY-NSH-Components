import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1374 TrackRow: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1374" } });
  await measure(app, "1374 TrackRow mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1374 TRACKROW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
