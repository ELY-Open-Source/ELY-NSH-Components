import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0767 TripTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0767" } });
  await measure(app, "0767 TripTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0767 TRIPTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
