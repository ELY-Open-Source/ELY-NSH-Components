import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2042 SponsoredLabel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2042" } });
  await measure(app, "2042 SponsoredLabel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2042 SPONSOREDLABEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
