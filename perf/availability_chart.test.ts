import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2330 AvailabilityChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2330" } });
  await measure(app, "2330 AvailabilityChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2330 AVAILABILITYCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
