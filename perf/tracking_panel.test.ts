import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1415 TrackingPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1415" } });
  await measure(app, "1415 TrackingPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1415 TRACKINGPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
