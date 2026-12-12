import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2463 VolunteerRoster: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2463" } });
  await measure(app, "2463 VolunteerRoster theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
