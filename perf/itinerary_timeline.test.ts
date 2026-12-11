import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1824 ItineraryTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1824" } });
  await measure(app, "1824 ItineraryTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1824 ITINERARYTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
