import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2330 AvailabilityChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2330" } });
  await measure(app, "2330 AvailabilityChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
