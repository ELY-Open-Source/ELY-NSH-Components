import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2040 SponsorBadge: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2040" } });
  await measure(app, "2040 SponsorBadge theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
