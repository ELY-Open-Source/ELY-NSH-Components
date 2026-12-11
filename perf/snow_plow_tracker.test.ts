import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2484 SnowPlowTracker: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2484" } });
  await measure(app, "2484 SnowPlowTracker mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2484 SNOWPLOWTRACKER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
