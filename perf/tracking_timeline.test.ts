import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0706 TrackingTimeline: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0706" } });
  await measure(app, "0706 TrackingTimeline theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
