import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2040 SponsorBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2040" } });
  await measure(app, "2040 SponsorBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2040 SPONSORBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
