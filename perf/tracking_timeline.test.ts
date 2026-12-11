import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0706 TrackingTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0706" } });
  await measure(app, "0706 TrackingTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0706 TRACKINGTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
