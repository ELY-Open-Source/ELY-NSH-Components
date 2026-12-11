import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0705 TrackingSearch: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0705" } });
  await measure(app, "0705 TrackingSearch mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0705 TRACKINGSEARCH");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
