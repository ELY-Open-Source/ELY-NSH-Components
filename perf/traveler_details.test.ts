import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1803 TravelerDetails: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1803" } });
  await measure(app, "1803 TravelerDetails mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1803 TRAVELERDETAILS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
