import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1275 TrackLane: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1275" } });
  await measure(app, "1275 TrackLane mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1275 TRACKLANE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
